//! The control a screen opens on.

use crate::geometry::{Point, Size};
use crate::view::{InputMask, Interactions, Node, Stacking, View};

/// A view a screen opens on: built by
/// [`default_focus`](crate::Modifiers::default_focus). It draws and declares
/// as its child, and names the first focus stop inside as where the screen
/// opens.
pub(crate) struct DefaultFocus<V> {
    child: V,
}

impl<V> DefaultFocus<V> {
    /// `child`, which the screen opens on.
    pub(crate) fn new(child: V) -> Self {
        DefaultFocus { child }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for DefaultFocus<V> {}
impl<V: Node<M>, M> Node<M> for DefaultFocus<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let start = out.declared();
        self.child.interactions(origin, out);
        out.mark_from(start, InputMask::PREFERRED, true);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for DefaultFocus<V> {
    crate::view::primitive!(M);
}
