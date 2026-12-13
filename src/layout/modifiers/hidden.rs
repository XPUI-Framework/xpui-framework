//! A view that keeps its space but shows nothing.

use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Stacking, View};

/// A view that keeps its place in the layout but draws and declares nothing:
/// a blank as large as the view, for room a component keeps the same
/// whatever it shows.
///
/// Not public: an app leaves a view out with
/// [`visible`](crate::Modifiers::visible), which takes its space too.
pub(crate) struct Hidden<V> {
    child: V,
}

/// `view`'s space, with nothing drawn or declared in it.
pub(crate) fn hidden<M, V: View<M>>(view: V) -> Hidden<impl Node<M>> {
    Hidden {
        child: View::lower(view, Seal),
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Hidden<V> {}
impl<V: Node<M>, M> Node<M> for Hidden<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, _origin: Point) {}

    fn interactions(&mut self, _origin: Point, _out: &mut Interactions<M>) {}

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for Hidden<V> {
    crate::view::primitive!(M);
}
