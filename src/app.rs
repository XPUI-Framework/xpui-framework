//! A screen stack the framework owns, for a host that has none of its own.
//!
//! A C++ firmware with an activity stack drives one [`Driver`] at a time and
//! needs nothing here. Everything else — a desktop simulator, a bare-metal
//! Rust binary, the example gallery — has no such owner, and this is it.
//!
//! `no_run` because the loop only ends when the last screen finishes, and this
//! one never does:
//!
//! ```rust,no_run
//! # use xpui::{App, NavigationScreen, Screen, Text, View, vstack};
//! # struct MainMenu;
//! # impl MainMenu { fn new() -> MainMenu { MainMenu } }
//! # impl Screen for MainMenu {
//! #     type Message = ();
//! #     fn body(&self) -> impl View<()> {
//! #         NavigationScreen::new(vstack![0; Text::new("Main menu")])
//! #     }
//! #     fn update(&mut self, _message: ()) {}
//! # }
//! # xpui::testing::install();
//! let mut app = App::new(MainMenu::new());
//! while app.is_running() {
//!     app.tick();          // input, then any navigation it asked for
//!     app.render_if_dirty();
//! }
//! ```
//!
//! [`Navigator`] is installed as a `&'static` and `App` needs `&mut self` to
//! pump frames, so what the navigator writes lives in a leaked shell
//! that `App` drains between frames. The same split keeps `dismiss()` — called
//! from inside a frame, while `App` holds `&mut` on the running screen — from
//! popping the screen that is running.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::host::{self, Input, Navigator};
use crate::screen::{Driver, Runtime, Screen};

mod cover;
mod splash;

/// What the navigator writes and [`App`] reads, in its own allocation.
pub(crate) struct AppShell {
    finish: AtomicBool,
    /// Only ever `store`d and `load`ed, never swapped: see `host::chrome`'s `NEEDS_PAINT`.
    pending: UnsafeCell<Option<Box<dyn Driver>>>,
    title: UnsafeCell<&'static str>,
    /// How many screens the stack holds.
    depth: AtomicUsize,
}

// Safety: `App` pumps frames from one thread and the navigator is only touched
// from inside a frame, so each `UnsafeCell` has one accessor at a time. Two
// threads inside `present` would alias `&mut` — undefined behaviour, not a
// clean error. A host that renders on a second task must not use `App`; it
// implements `Navigator` over its own synchronisation.
unsafe impl Sync for AppShell {}

impl AppShell {
    fn new() -> Self {
        AppShell {
            finish: AtomicBool::new(false),
            pending: UnsafeCell::new(None),
            title: UnsafeCell::new(""),
            depth: AtomicUsize::new(0),
        }
    }

    /// Reads and clears the finish request.
    fn take_finish(&self) -> bool {
        if self.finish.load(Ordering::Relaxed) {
            self.finish.store(false, Ordering::Relaxed);
            return true;
        }
        false
    }

    /// Takes the queued screen out before any of it runs: `on_enter` on the
    /// new screen may call `present` again, and a still-occupied slot would
    /// lose that screen or re-enter a borrow.
    fn take_pending(&self) -> Option<Box<dyn Driver>> {
        // Safety: see the `Sync` impl — one accessor at a time.
        unsafe { (*self.pending.get()).take() }
    }

    fn set_title(&self, title: &'static str) {
        // Safety: see the `Sync` impl.
        unsafe { *self.title.get() = title }
    }
}

impl Navigator for AppShell {
    fn screen_title(&self) -> &'static str {
        // Safety: see the `Sync` impl. The value is a `&'static str` the app
        // stored, never a borrow out of the stack, so popping cannot dangle it.
        unsafe { *self.title.get() }
    }

    fn dismiss(&self) {
        self.finish.store(true, Ordering::Relaxed);
    }

    fn can_go_back(&self) -> bool {
        self.depth.load(Ordering::Relaxed) > 1
    }

    fn present(&self, screen: Box<dyn Driver>) -> Option<Box<dyn Driver>> {
        // Safety: see the `Sync` impl.
        let slot = unsafe { &mut *self.pending.get() };
        match slot {
            // One push per frame. Handing the second back rather than
            // overwriting means a screen that pushed twice finds out.
            Some(_) => Some(screen),
            None => {
                *slot = Some(screen);
                None
            }
        }
    }
}

/// Which way in last acted on a home gesture, so the other can tell it is
/// looking at the same one.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Home {
    /// `tick` read it from the host's input.
    Tick,
    /// The host called `home_gesture` itself.
    Host,
}

/// A stack of screens, and the frame loop that drives the top one.
#[doc = include_str!("app/app.md")]
pub struct App {
    stack: Vec<Box<dyn Driver>>,
    shell: &'static AppShell,
    dirty: bool,
    /// Whether the root screen may be finished. See [`App::keep_root`].
    keep_root: bool,
    /// Set by whichever of `tick` and `home_gesture` acted on a home gesture,
    /// and taken by the next of either. See [`App::home_gesture`].
    home: Option<Home>,
    /// The first screen, while a splash stands in for it.
    build: Option<splash::Build>,
    /// What [`App::load`] does; set only by [`App::splash`].
    loader: Option<fn(&mut App) -> bool>,
}

impl App {
    /// Starts an app showing `root`, and installs the navigator behind it.
    ///
    /// The shell is leaked on purpose: it must outlive every screen that could
    /// call into it, it is one small allocation, and it lives as long as the
    /// program does anyway.
    pub fn new<S: Screen + 'static>(root: S) -> Self {
        App::start(Box::new(Runtime::new(root)))
    }

    /// Starts an app driving `root`: a screen's runtime, or a splash.
    fn start(root: Box<dyn Driver>) -> Self {
        let shell: &'static AppShell = Box::leak(Box::new(AppShell::new()));
        // Safety: nothing has rendered yet, and `App` is single-threaded.
        unsafe { host::install_navigator(shell) };

        let mut app = App {
            stack: Vec::new(),
            shell,
            dirty: true,
            keep_root: false,
            home: None,
            build: None,
            loader: None,
        };
        // Not `push`: the root has nothing under it, and an app that never
        // pushes another screen then carries no back arrow.
        app.push_driver(root, true);
        app
    }

    /// Refuses to finish the root screen, for a host with nothing underneath it.
    ///
    /// A window and a C++ host have somewhere to return to, so by default the
    /// last screen finishing ends the app. A device does not: the stack
    /// emptying stops the frame loop, and a board that stops answering is
    /// indistinguishable from one that crashed. Declining the pop, rather than
    /// withholding `Key::Back`, leaves the key's other two meanings — a
    /// screen claiming it, an open edit cancelling with it — alone.
    pub fn keep_root(mut self) -> Self {
        self.keep_root = true;
        self
    }

    /// Pushes a screen and marks the app dirty, without painting it.
    ///
    /// The screen's `on_enter` runs here. Nothing reaches the panel until the
    /// host next calls [`render`](App::render) or
    /// [`render_if_dirty`](App::render_if_dirty).
    pub fn push<S: Screen + 'static>(&mut self, screen: S) {
        crate::screen::link_back_arrow();
        self.push_driver(Box::new(Runtime::new(screen)), true);
    }

    /// Pushes `screen`, covering what it hides first when `tell`: a screen
    /// replacing the top one hides nothing new.
    fn push_driver(&mut self, mut screen: Box<dyn Driver>, tell: bool) {
        if tell {
            self.cover_for(screen.is_overlay());
        }
        self.shell.set_title(screen.title().unwrap_or(""));
        // The depth it will have, so `can_go_back` is right in `on_enter`.
        self.shell
            .depth
            .store(self.stack.len() + 1, Ordering::Relaxed);
        screen.on_enter();
        self.stack.push(screen);
        self.dirty = true;
    }

    /// Pops the top screen, returning whether anything was there.
    ///
    /// The popped screen is returned to the caller rather than dropped here:
    /// its `Drop` may run screen code that calls back into the navigator, and
    /// that must not happen while the stack is mid-edit. The caller drops it
    /// before what shows again is uncovered or a replacement enters, so what
    /// it held is free for them.
    fn pop(&mut self) -> Option<Box<dyn Driver>> {
        let mut screen = self.stack.pop()?;
        self.shell.depth.store(self.stack.len(), Ordering::Relaxed);
        screen.on_exit();
        self.shell
            .set_title(self.stack.last().and_then(|top| top.title()).unwrap_or(""));
        self.dirty = true;
        Some(screen)
    }

    /// Whether any screen is left.
    ///
    /// The loop ends when the last one finishes.
    pub fn is_running(&self) -> bool {
        !self.stack.is_empty()
    }

    /// How many screens are on the stack.
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Whether the screen on top is a root this app refuses to finish.
    fn is_root_kept(&self) -> bool {
        self.keep_root && self.stack.len() <= 1
    }

    /// Whether the screen has changed since it was last painted.
    pub fn is_dirty(&self) -> bool {
        self.dirty || crate::host::chrome::needs_paint()
    }

    /// Marks the screen as needing a repaint, for a host reacting to something
    /// the framework cannot see — a window resize, say.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// One frame of input, then whatever navigation it asked for.
    ///
    /// The home gesture is part of that input: when the host's input reports
    /// one, this offers it as [`home_gesture`](App::home_gesture) does, before
    /// the screen left on top runs its frame.
    ///
    /// Behind a [`splash`](App::splash) the host has not [`load`](App::load)ed,
    /// this frame builds the screen instead, and its input goes nowhere.
    pub fn tick(&mut self) {
        // A host that never called `load` builds the screen here. This frame's
        // input was aimed at the splash, so the screen nobody has seen yet
        // does not get it.
        if self.load() {
            // A gesture the host reported at the splash is spent with it,
            // so the next frame reads its own.
            self.home = None;
            return;
        }
        // A host that called `home_gesture` since the last frame was reporting
        // this frame's gesture, so it is not acted on a second time here.
        if self.home.take() != Some(Home::Host) && Input::was_home_gesture() {
            self.unwind_home();
            self.home = Some(Home::Tick);
        }

        // The borrow on the stack ends here, before anything can edit it.
        if let Some(top) = self.stack.last_mut() {
            top.run_loop();
        }

        // Order is pop-then-push, so a screen that finishes itself and opens a
        // replacement in one frame ends up with the replacement on top of the
        // screen it came from, not on top of itself.
        // Both read before either is acted on, and both read even when the
        // request is declined: a finish left set would fire against whatever
        // was pushed next, frames later and on a different screen.
        let asked = self.shell.take_finish();
        let next = self.shell.take_pending();

        // A root being *replaced* is not being emptied, so it pops as usual and
        // the replacement becomes the new root. Declining here as well would
        // leave the old screen under the new one for the life of the firmware —
        // a splash under a menu, on a 64 kB heap — and would reverse the
        // pop-then-push order the rest of this block exists to keep.
        let keep = self.is_root_kept() && next.is_none();
        let finished = (asked && !keep).then(|| self.pop()).flatten();
        let popped = finished.is_some();
        let hid = finished.as_ref().is_some_and(|screen| !screen.is_overlay());
        // After the stack edit, so a screen's `Drop` cannot re-enter it:
        // anything it asks for lands on the next frame.
        drop(finished);
        match next {
            Some(next) => self.push_driver(next, !popped),
            None => self.uncover_after(!hid),
        }
    }

    /// Paints the top screen, and whatever it is transparent over.
    pub fn render(&mut self) {
        // Cleared before painting, not after: this paint answers the requests
        // that exist now, and one made *during* it is about the next frame.
        self.dirty = false;
        crate::host::chrome::clear_needs_paint();

        if self.stack.is_empty() {
            return;
        }
        // An overlay does not clear, so whatever sits under it has to be
        // painted first or it overlays a stale panel. Capped one short of the
        // stack, since the bottom screen has nothing beneath it to reveal.
        let overlays = self
            .stack
            .iter()
            .rev()
            .take_while(|screen| screen.is_overlay())
            .count()
            .min(self.stack.len() - 1);

        // Each screen paints as if it were on top: its own title, and a way
        // back only if there is a screen under it.
        for index in (self.stack.len() - overlays - 1)..self.stack.len() {
            self.shell.depth.store(index + 1, Ordering::Relaxed);
            self.shell
                .set_title(self.stack[index].title().unwrap_or(""));
            self.stack[index].render();
        }
        crate::screen::back_painted(); // once a frame: where the top screen left the way back
    }

    /// Paints only when something changed, returning whether it painted.
    ///
    /// E-ink takes a second or more to refresh, so an unconditional repaint is
    /// not free.
    pub fn render_if_dirty(&mut self) -> bool {
        if !self.is_dirty() || self.stack.is_empty() {
            return false;
        }
        self.render();
        true
    }

    /// Offers the system home gesture to the top screen, and pops everything
    /// down to the root if nothing claims it.
    ///
    /// [`tick`](App::tick) already calls this when the host's input reports the
    /// gesture, so a host need not. One that still does is not acted on twice:
    /// a call straight after a `tick` that handled the gesture does nothing,
    /// and a `tick` straight after a call leaves that frame's gesture alone.
    pub fn home_gesture(&mut self) {
        if self.home.take() == Some(Home::Tick) {
            return;
        }
        self.unwind_home();
        self.home = Some(Home::Host);
    }

    fn unwind_home(&mut self) {
        if let Some(top) = self.stack.last_mut()
            && top.handle_home_gesture()
        {
            return;
        }
        let mut popped = Vec::new();
        while self.stack.len() > 1 {
            popped.extend(self.pop());
        }
        // All gone before the root shows again; none, or only overlays, hid
        // nothing.
        let overlays = popped.iter().all(|screen| screen.is_overlay());
        drop(popped);
        self.uncover_after(overlays);
    }
}
