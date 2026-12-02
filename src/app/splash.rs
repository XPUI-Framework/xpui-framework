//! A message on the panel while the first screen is being built.

use alloc::boxed::Box;
use core::cell::RefCell;

use super::App;
use crate::geometry::{Point, Size};
use crate::screen::{Driver, Runtime, Screen};
use crate::view::View;

/// The screen a splash is: its view, and nothing to do.
struct Splash<V>(RefCell<V>);

impl<V: View<()> + 'static> Screen for Splash<V> {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Lent(&self.0)
    }

    fn update(&mut self, _message: ()) {}
}

/// The splash's own view, lent to each frame rather than rebuilt for it.
struct Lent<'a, V>(&'a RefCell<V>);

impl<V: View<()>> View<()> for Lent<'_, V> {
    fn measure(&mut self, available: Size) {
        self.0.borrow_mut().measure(available);
    }

    fn size(&self) -> Size {
        self.0.borrow().size()
    }

    fn render(&self, origin: Point) {
        self.0.borrow().render(origin);
    }
}

/// Builds the first screen, once.
pub(super) type Build = Box<dyn FnOnce() -> Box<dyn Driver>>;

impl App {
    /// Starts an app showing `view` while `build` makes its first screen:
    /// usually a [`LoadingView`](crate::LoadingView).
    ///
    /// For a screen slow to make (a puzzle generated, a log read): the host
    /// paints the message, then calls [`load`](App::load), which builds the
    /// screen and swaps it in for the message. A host that never calls it
    /// still gets the screen, on the first [`tick`](App::tick).
    ///
    /// ```rust
    /// # use xpui::{App, LoadingView, Screen, Text, View};
    /// # struct Puzzle;
    /// # impl Screen for Puzzle {
    /// #     type Message = ();
    /// #     fn body(&self) -> impl View<()> { Text::new("Puzzle") }
    /// #     fn update(&mut self, _: ()) {}
    /// # }
    /// # xpui::testing::install();
    /// let mut app = App::splash(LoadingView::new("Making a puzzle…"), || Puzzle);
    /// app.render(); // the message reaches the panel
    /// assert!(app.load()); // the puzzle replaces it
    /// assert_eq!(app.depth(), 1);
    /// ```
    pub fn splash<S: Screen + 'static>(
        view: impl View<()> + 'static,
        build: impl FnOnce() -> S + 'static,
    ) -> Self {
        let mut app = App::new(Splash(RefCell::new(view)));
        app.build = Some(Box::new(move || {
            Box::new(Runtime::new(build())) as Box<dyn Driver>
        }));
        app.loader = Some(swap_in);
        app
    }

    /// Builds the screen a [`splash`](App::splash) stands for and puts it in
    /// the splash's place, returning whether there was one to build.
    ///
    /// A host calls it after the splash is on the panel, and paints again
    /// when it answers true.
    pub fn load(&mut self) -> bool {
        // Through a pointer only `splash` sets, so an app without a splash
        // links none of the building.
        self.loader.is_some_and(|load| load(self))
    }
}

/// [`App::load`]'s work, for an app that has a splash.
fn swap_in(app: &mut App) -> bool {
    let Some(build) = app.build.take() else {
        return false;
    };
    let screen = build();
    // Popped before the push, so the splash's slot goes to the screen and the
    // screen is the root, with no way back to a message.
    drop(app.pop());
    app.push_driver(screen);
    true
}
