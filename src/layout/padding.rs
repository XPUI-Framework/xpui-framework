//! Insets a child from its parent's edges.

use alloc::boxed::Box;

use crate::geometry::{Insets, Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Stacking, View};

/// Surrounds a child with empty space: what
/// [`padding`](crate::Modifiers::padding) and
/// [`margin`](crate::Modifiers::margin) return, the one way to build it.
///
/// ```rust
/// # use xpui::modified::Padding;
/// # use xpui::{Insets, Modifiers, Text};
/// # xpui::testing::install();
/// let _: Padding<()> = Text::new("Body").padding(12);
/// let _: Padding<()> = Text::new("Body").padding(Insets::symmetric(16, 8));
/// ```
pub struct Padding<'a, M> {
    child: Box<dyn Node<M> + 'a>,
    insets: Insets,
    measured: Size,
}

impl<'a, M> Padding<'a, M> {
    /// `child` inset by `insets`.
    pub(crate) fn new(child: impl View<M> + 'a, insets: Insets) -> Self
    where
        M: 'static,
    {
        Padding {
            child: Node::into_box(View::lower(child, Seal)),
            insets,
            measured: Size::ZERO,
        }
    }

    /// Where the child sits. Shared so `render` and `interactions` cannot drift.
    fn child_origin(&self, origin: Point) -> Point {
        origin.offset(self.insets.left, self.insets.top)
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Padding<'_, M> {}
impl<M> Node<M> for Padding<'_, M> {
    fn measure(&mut self, available: Size) {
        let insets = self.insets;
        self.child
            .measure(available.shrink(insets.horizontal(), insets.vertical()));

        let child = self.child.size();
        self.measured = Size::new(
            child.width + insets.horizontal(),
            child.height + insets.vertical(),
        );
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::layout::end_outline();
        self.child.render(self.child_origin(origin));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let at = self.child_origin(origin);
        self.child.interactions(at, out);
    }

    /// Padding is as flexible as what it wraps, so wrapping a spacer in padding
    /// keeps it flexible.
    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<M> View<M> for Padding<'_, M> {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests;
