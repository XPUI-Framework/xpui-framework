//! Insets that are floors, with the view centred across what is offered.

use crate::geometry::{Insets, Point, Size};
use crate::layout::UNBOUNDED;
use crate::view::{Element, Interactions, Node, Stacking};

/// A view inset by at least `insets`, centred left to right in the space it
/// is offered as far as the insets allow.
///
/// Built by [`padding_centred`](crate::Modifiers::padding_centred). For a
/// board with labels hanging off one side: the room the labels need is an
/// inset, yet the board itself sits in the middle of the screen wherever
/// that leaves the labels their room, and moves over only as far as they
/// need where it does not. It takes the whole width it is offered (when that
/// is bounded), so wrap a view that is as wide as it draws, not one that
/// fills what it is given.
///
/// ```rust
/// # use xpui::{Insets, Modifiers, Rectangle};
/// # xpui::testing::install();
/// // A 100 px board, 60 px kept on its left for labels.
/// let insets = Insets { top: 0, right: 0, bottom: 0, left: 60 };
/// let board = Modifiers::<()>::frame(Rectangle::new(), 100, 100);
/// Modifiers::<()>::padding_centred(board, insets);
/// ```
pub struct PaddingCentred<V: ?Sized> {
    insets: Insets,
    lead: i32,
    size: Size,
    // Last, so the measuring below, kept out of line, is linked once for
    // every child rather than once for each.
    child: V,
}

impl<V> PaddingCentred<V> {
    /// `child`, inset by at least `insets` and centred across.
    pub(crate) fn new(child: V, insets: Insets) -> Self {
        PaddingCentred {
            child,
            insets,
            lead: 0,
            size: Size::ZERO,
        }
    }

    fn child_origin(&self, origin: Point) -> Point {
        origin.offset(self.lead, self.insets.top)
    }
}

impl<M> PaddingCentred<dyn Node<M> + '_> {
    #[inline(never)]
    fn measure_dyn(&mut self, available: Size) {
        let insets = self.insets;
        self.child
            .measure(available.shrink(insets.horizontal(), insets.vertical()));
        let child = self.child.size();
        let (mut lead, mut width) = (insets.left, child.width + insets.horizontal());
        if (0..UNBOUNDED).contains(&available.width) {
            // The middle, but never into the right inset or the left one.
            let free = available.width - child.width;
            lead = (free / 2).min(free - insets.right).max(insets.left);
            width = width.max(available.width);
        }
        self.lead = lead;
        self.size = Size::new(width, child.height + insets.vertical());
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for PaddingCentred<V> {}
impl<V: Node<M>, M> Node<M> for PaddingCentred<V> {
    fn measure(&mut self, available: Size) {
        PaddingCentred::<dyn Node<M>>::measure_dyn(self, available);
    }

    fn size(&self) -> Size {
        self.size
    }

    fn render(&self, origin: Point) {
        self.child.render(self.child_origin(origin));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let at = self.child_origin(origin);
        self.child.interactions(at, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for PaddingCentred<V> {}
impl<V: Node<M>, M> Element<M> for PaddingCentred<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
