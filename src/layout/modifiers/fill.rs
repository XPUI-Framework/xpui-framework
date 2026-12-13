//! All the room a view is offered, on both axes: LoadingView's layout.

use crate::geometry::{Point, Size};
use crate::layout::{Alignment2D, INFINITY};
use crate::view::{Interactions, Node, Stacking, View};

/// A view filling every bounded axis it is offered, centred in it.
///
/// Crate-private: apps write `.frame(NATURAL.max_width(INFINITY).max_height(INFINITY))`.
/// This is the same layout without the frame's whole rule, for the splash,
/// so an app whose only fill is its splash links none of that rule.
pub(crate) struct Fill<V: ?Sized> {
    measured: Size,
    offset: Point,
    // Last, so the layout below can be shared by every child rather than
    // copied for each.
    child: V,
}

impl<V> Fill<V> {
    pub(crate) fn new(child: V) -> Self {
        Fill {
            child,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
        }
    }
}

impl<M> Fill<dyn Node<M> + '_> {
    #[inline(never)]
    fn measure_dyn(&mut self, available: Size) {
        self.child.measure(available);
        let child = self.child.size();
        let fill = |offered: i32, own: i32| match offered >= INFINITY {
            true => own,
            false => offered.max(own),
        };
        self.measured = Size::new(
            fill(available.width, child.width),
            fill(available.height, child.height),
        );
        self.offset = Alignment2D::CENTER.offset(self.measured, child);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Fill<V> {}
impl<V: Node<M>, M> Node<M> for Fill<V> {
    fn measure(&mut self, available: Size) {
        Fill::<dyn Node<M>>::measure_dyn(self, available);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        super::placed::render_at(&self.child, origin, self.offset);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        super::placed::interactions_at(&mut self.child, origin, self.offset, out);
    }

    /// As flexible as its child.
    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: self.child.stacking().flexible,
            counts_across: true,
        }
    }
}

impl<V: Node<M>, M> View<M> for Fill<V> {
    crate::view::primitive!(M);
}
