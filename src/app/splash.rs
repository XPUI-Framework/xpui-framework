//! A message on the panel while the first screen is being built.

use alloc::boxed::Box;

use super::App;
use crate::geometry::Point;
use crate::host::{Renderer, ValueMode, Walk, set_value_mode};
use crate::screen::{Driver, Runtime, Screen};
use crate::view::engine::Seal;
use crate::view::{Node, View};

/// The screen a splash is: its view, painted on a clear panel, and nothing
/// to do. A driver of its own rather than a [`Screen`] in a [`Runtime`], so
/// it builds no tree and carries none of a screen's input handling, which a
/// splash never gets: the first tick builds the screen instead.
struct Splash<V>(V);

impl<V: Node<()>> Driver for Splash<V> {
    fn on_enter(&mut self) {}

    fn run_loop(&mut self) {}

    fn on_exit(&mut self) {}

    fn render(&mut self) {
        Renderer::clear();
        set_value_mode(ValueMode::None, Walk::Column);
        self.0.measure(Renderer::screen_size());
        self.0.render(Point::ORIGIN);
    }

    fn handle_home_gesture(&mut self) -> bool {
        false
    }

    fn title(&self) -> Option<&'static str> {
        None
    }

    fn is_overlay(&self) -> bool {
        false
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
    /// # use xpui::testing::Node;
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
        let mut app = App::start(Box::new(Splash(View::lower(view, Seal))));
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
    app.push_driver(screen, false);
    true
}

#[cfg(test)]
mod tests {
    use super::Splash;
    use crate::screen::Driver;
    use crate::view::View;
    use crate::view::engine::Seal;
    use crate::{LoadingView, testing};

    #[test]
    fn a_splash_is_its_view_painted_on_a_clear_panel() {
        // What a splash keeps on the heap is its view: no screen runtime,
        // whose focus, scroll and input handling a splash never uses.
        let view = View::lower(LoadingView::new("Making a puzzle"), Seal);
        let alone = size_of_val(&view);
        testing::install();
        testing::reset();
        let mut splash = Splash(view);
        assert_eq!(size_of_val(&splash), alone);
        splash.render();
        let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
        assert!(lines[0].starts_with("clear"), "{lines:?}");
        assert!(
            lines
                .iter()
                .any(|line| line.contains("\"Making a puzzle\""))
        );
        assert_eq!((splash.title(), splash.is_overlay()), (None, false));
    }
}
