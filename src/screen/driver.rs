//! A screen with its type erased.
//!
//! [`Screen`](super::Screen) returns `impl View`, so it is deliberately never a
//! trait object. `Runtime<S>` erases the screen type behind this instead, which
//! is what a host's lifecycle entry points dispatch through.

use super::runtime::Core;
use super::{Runtime, Screen};

/// A screen with its type erased, so a host can drive one without knowing
/// which `Screen` it is.
///
/// The lifecycle entry points live in the host crate.
pub trait Driver {
    /// The screen was pushed, before its first frame.
    fn on_enter(&mut self);
    /// A screen pushed over this one hides it.
    fn on_cover(&mut self) {}
    /// The screen hiding this one was popped, and this one shows again.
    fn on_uncover(&mut self) {}
    /// Ticks the screen, then handles one frame of input.
    ///
    /// Called on every frame, quiet ones included, or `tick` never runs.
    fn run_loop(&mut self);
    /// The screen is being popped.
    fn on_exit(&mut self);
    /// Paints the screen.
    fn render(&mut self);
    /// Offers the home gesture; `true` means the screen consumed it.
    fn handle_home_gesture(&mut self) -> bool;

    /// This screen's title, for a host that shows one.
    ///
    /// A host owning a stack of these has no other way to ask: `Screen` is
    /// never a trait object, so the title has to come through here.
    fn title(&self) -> Option<&'static str>;

    /// Whether this screen paints over what is already on the panel.
    ///
    /// A host stacking screens needs this to know it must repaint whatever
    /// sits underneath before drawing this one — an overlay deliberately does
    /// not clear, so without the screen beneath it there is nothing to overlay.
    fn is_overlay(&self) -> bool;
}

impl<S: Screen> Driver for Runtime<S> {
    // Every hook that may change the screen's state says so first: see
    // `Runtime::check_kept`.

    fn on_enter(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.forget();
        self.screen.on_enter();
    }

    fn on_cover(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.cover();
        self.screen.on_cover();
    }

    fn on_uncover(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.uncover();
        self.screen.on_uncover();
    }

    fn run_loop(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.frame();
    }

    fn on_exit(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.forget();
        self.screen.on_exit();
    }

    fn render(&mut self) {
        let core: &mut Core<'_, S::Message> = self;
        core.render();
    }

    fn handle_home_gesture(&mut self) -> bool {
        let core: &mut Core<'_, S::Message> = self;
        core.forget();
        self.screen.handle_home_gesture()
    }

    fn title(&self) -> Option<&'static str> {
        self.screen.title()
    }

    fn is_overlay(&self) -> bool {
        self.screen.is_overlay()
    }
}
