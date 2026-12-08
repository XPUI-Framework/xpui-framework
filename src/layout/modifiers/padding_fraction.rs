//! An inset in proportion to the space a view is offered.

use crate::geometry::{Point, Size};
use crate::layout::UNBOUNDED;
use crate::view::{Element, Interactions, Node, Stacking};

/// A view inset on every side by a fraction of the space it is offered.
///
/// Built by [`padding_fraction`](crate::Modifiers::padding_fraction). For art
/// that keeps its proportions at every size: a dot over the middle quarter of
/// a cell is the cell inset by three eighths, whatever the cell's size. Each
/// axis is inset by its own extent's share, never past its middle; an
/// unbounded axis, as in a scroll view, is not inset.
///
/// ```rust
/// # use xpui::{Ink, Modifiers, Rectangle};
/// # xpui::testing::install();
/// // A square over the middle quarter of the space it is given.
/// Modifiers::<()>::padding_fraction(Rectangle::new().fill(Ink::White), 3, 8);
/// ```
pub struct PaddingFraction<V> {
    child: V,
    part: i16,
    whole: i16,
    most: i32,
    inset: Size,
}

impl<V> PaddingFraction<V> {
    /// `child`, inset on every side by `part` / `whole` of the space it is
    /// offered: at most half of it, and none for a `whole` of zero or less.
    pub(crate) fn new(child: V, part: i32, whole: i32) -> Self {
        // Bounded so `extent % whole * part` cannot overflow.
        let whole = whole.min(i16::MAX.into());
        PaddingFraction {
            child,
            part: if whole > 0 {
                part.clamp(0, whole) as i16
            } else {
                0
            },
            whole: whole.max(1) as i16,
            most: UNBOUNDED,
            inset: Size::ZERO,
        }
    }

    /// Insets by at most `most` pixels, however large the space.
    ///
    /// For a frame that thickens with its cell up to a weight and no
    /// further: the inside of sudoku's cursor is the cell inset by a
    /// twelfth, at most 5 px.
    pub fn at_most(mut self, most: i32) -> Self {
        self.most = most.max(0);
        self
    }

    /// `part` / `whole` of `extent`, rounded down, at most half of it and
    /// at most [`at_most`](Self::at_most).
    fn inset(&self, extent: i32) -> i32 {
        if !(0..UNBOUNDED).contains(&extent) {
            return 0;
        }
        let (part, whole) = (i32::from(self.part), i32::from(self.whole));
        // extent * part / whole, without the product.
        let inset = extent / whole * part + extent % whole * part / whole;
        inset.min(extent / 2).min(self.most)
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for PaddingFraction<V> {}
impl<V: Node<M>, M> Node<M> for PaddingFraction<V> {
    fn measure(&mut self, available: Size) {
        self.inset = Size::new(self.inset(available.width), self.inset(available.height));
        self.child.measure(Size::new(
            available.width - 2 * self.inset.width,
            available.height - 2 * self.inset.height,
        ));
    }

    fn size(&self) -> Size {
        let child = self.child.size();
        Size::new(
            child.width + 2 * self.inset.width,
            child.height + 2 * self.inset.height,
        )
    }

    fn render(&self, origin: Point) {
        self.child
            .render(origin.offset(self.inset.width, self.inset.height));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let at = origin.offset(self.inset.width, self.inset.height);
        self.child.interactions(at, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for PaddingFraction<V> {}
impl<V: Node<M>, M> Element<M> for PaddingFraction<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
