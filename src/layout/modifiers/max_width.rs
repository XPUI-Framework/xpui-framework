//! A cap on the width a view is offered.

use crate::geometry::{Point, Size};
use crate::view::{Element, Interactions, Node, Stacking};

/// A view offered no more than a given width, however much there is.
///
/// Built by [`max_width`](crate::Modifiers::max_width). For a column of text
/// on a wide panel, where a line running the whole width is hard to read.
///
/// ```rust
/// # use xpui::{Modifiers, Text};
/// # xpui::testing::install();
/// Modifiers::<()>::max_width(Text::new("A paragraph of rules.").wrap(), 480);
/// ```
pub struct MaxWidth<V> {
    child: V,
    cap: Cap,
}

/// How much of the offered width a [`MaxWidth`] passes on.
#[derive(Clone, Copy)]
enum Cap {
    /// At most this many pixels.
    Pixels(i32),
    /// This share of it, `numerator / denominator`, rounded down.
    Share(i32, i32),
}

impl<V> MaxWidth<V> {
    /// `child`, offered at most `width` pixels across.
    pub(crate) fn new(child: V, width: i32) -> Self {
        MaxWidth {
            child,
            cap: Cap::Pixels(width.max(0)),
        }
    }

    /// `child`, offered at most `numerator / denominator` of the width it is
    /// offered, rounded down: half is `(1, 2)`. A share past the whole is the
    /// whole, and a denominator under 1 offers nothing.
    pub fn share(child: V, numerator: i32, denominator: i32) -> Self {
        MaxWidth {
            child,
            cap: Cap::Share(numerator.max(0), denominator),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for MaxWidth<V> {}
impl<V: Node<M>, M> Node<M> for MaxWidth<V> {
    fn measure(&mut self, available: Size) {
        let width = match self.cap {
            Cap::Pixels(width) => available.width.min(width),
            Cap::Share(_, denominator) if denominator < 1 => 0,
            Cap::Share(numerator, denominator) => {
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

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for MaxWidth<V> {}
impl<V: Node<M>, M> Element<M> for MaxWidth<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
