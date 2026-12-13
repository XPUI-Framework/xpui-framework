//! The screen as the runtime's code sees it: through a trait object, so that
//! code is built once per message type rather than once per screen.

use super::{Core, Paint};
use crate::geometry::Point;
use crate::host::{Key, Renderer, SwipeDir};
use crate::screen::Screen;
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};

/// A [`Screen`] seen through a trait object, so the runtime's code is built
/// once per message type rather than once per screen: two screens sending the
/// same `Msg` share one copy of the routing, focus and painting below.
///
/// `Screen::body` returns `impl View`, so it cannot be called through a trait
/// object; [`walk`](Page::walk) builds the tree for the runtime instead, on
/// the stack, as `body()` always was, and hands it to [`walk_tree`], which is
/// built once per message type like the rest. Building is all a screen type
/// adds.
pub(crate) trait Page<M> {
    /// Builds and measures the tree, collects its interactions into `out`,
    /// and paints it if `runtime`, asked once they are collected, says to.
    /// Returns whether it painted.
    fn walk(&self, out: &mut Interactions<M>, runtime: &Core<'_, M>, paint: Paint) -> bool;
    /// [`Screen::update`].
    fn update(&mut self, message: M);
    /// [`Screen::on_key`].
    fn on_key(&self, key: Key) -> Option<M>;
    /// [`Screen::on_swipe`].
    fn on_swipe(&self, direction: SwipeDir) -> Option<M>;
    /// [`Screen::on_background_tap`].
    fn on_background_tap(&self, point: Point) -> Option<M>;
    /// [`Screen::is_overlay`].
    fn is_overlay(&self) -> bool;
    /// [`Screen::tick`].
    fn tick(&self) -> Option<M>;
}

impl<S: Screen> Page<S::Message> for S {
    fn walk(
        &self,
        out: &mut Interactions<S::Message>,
        runtime: &Core<'_, S::Message>,
        paint: Paint,
    ) -> bool {
        walk_tree(&mut lowered(self), out, runtime, paint)
    }

    fn update(&mut self, message: S::Message) {
        Screen::update(self, message);
    }

    fn on_key(&self, key: Key) -> Option<S::Message> {
        Screen::on_key(self, key)
    }

    fn on_swipe(&self, direction: SwipeDir) -> Option<S::Message> {
        Screen::on_swipe(self, direction)
    }

    fn on_background_tap(&self, point: Point) -> Option<S::Message> {
        Screen::on_background_tap(self, point)
    }

    fn is_overlay(&self) -> bool {
        Screen::is_overlay(self)
    }

    fn tick(&self) -> Option<S::Message> {
        Screen::tick(self)
    }
}

/// `screen`'s tree, lowered: in a frame of its own, so the screen `body`
/// builds, and the copy of it on its way to becoming the tree, are off the
/// stack by the time the tree is measured, walked and drawn.
#[inline(never)]
fn lowered<S: Screen>(screen: &S) -> impl Node<S::Message> {
    View::lower(screen.body(), Seal)
}

/// Measures `view`, collects its interactions into `out`, and paints it if
/// `runtime`, asked once they are collected, says to. Returns whether it
/// painted.
///
/// Through `&mut dyn`, so every screen sending `M` shares this copy, and a
/// second screen type adds only its [`lowered`].
fn walk_tree<M>(
    view: &mut dyn Node<M>,
    out: &mut Interactions<M>,
    runtime: &Core<'_, M>,
    paint: Paint,
) -> bool {
    crate::layout::lazy_stack::begin_layout();
    view.measure(Renderer::screen_size());
    // Only this screen's own walk can ask to hear of a tap on nothing.
    crate::host::stray::begin_walk();
    view.interactions(Point::ORIGIN, out);
    let painted = runtime.paints(out, paint);
    if painted {
        view.render(Point::ORIGIN);
    }
    painted
}
