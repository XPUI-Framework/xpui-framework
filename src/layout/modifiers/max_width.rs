//! A cap on the share of the width a view is offered.

use crate::geometry::{Point, Size};
use crate::view::{Interactions, Node, Stacking, View};

/// A view offered no more than a share of the width it is offered.
///
/// What an accessory beside a caption is offered in xpui's own components,
/// at most half the row: a group box's accessory, a progress view's figure.
/// Not public: an app caps a width in pixels with a frame's `max_width`.
pub(crate) struct MaxWidth<V> {
    child: V,
    numerator: i32,
    denominator: i32,
}

impl<V> MaxWidth<V> {
    /// `child`, offered at most `numerator / denominator` of the width it is
    /// offered, rounded down: half is `(1, 2)`. A share past the whole is the
    /// whole, and a denominator under 1 offers nothing.
    pub(crate) fn share(child: V, numerator: i32, denominator: i32) -> Self {
        MaxWidth {
            child,
            numerator: numerator.max(0),
            denominator,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for MaxWidth<V> {}
impl<V: Node<M>, M> Node<M> for MaxWidth<V> {
    fn measure(&mut self, available: Size) {
        let (numerator, denominator) = (self.numerator, self.denominator);
        let width = match denominator < 1 {
            true => 0,
            false => {
                // `width * numerator / denominator`, rounded down, in i32: a
                // 64-bit division links a routine of its own on a 32-bit device.
                let width = available.width.max(0);
                let share = (width / denominator)
                    .saturating_mul(numerator)
                    .saturating_add((width % denominator).saturating_mul(numerator) / denominator);
                available.width.min(share)
            }
        };
        self.child.measure(Size::new(width, available.height));
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for MaxWidth<V> {
    crate::view::primitive!(M);
}

/// `view`, offered at most half the width it is offered.
pub(crate) fn half_width<M, V: View<M>>(view: V) -> MaxWidth<impl Node<M>> {
    MaxWidth::share(View::lower(view, crate::view::engine::Seal), 1, 2)
}
