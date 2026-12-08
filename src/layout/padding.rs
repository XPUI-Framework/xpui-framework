//! Insets a child from its parent's edges.

use alloc::boxed::Box;

use crate::geometry::{Insets, Point, Size};
use crate::view::{Element, Interactions, Node, Stacking};

/// Surrounds a child with empty space.
///
/// ```rust
/// # use xpui::{Padding, Text};
/// # xpui::testing::install();
/// # let content = Text::new("Body");
/// # let _: Padding<()> =
/// Padding::all(content, 12)
/// # ;
/// # let content = Text::new("Body");
/// # let _: Padding<()> =
/// Padding::symmetric(content, 16, 8)
/// # ;
/// ```
pub struct Padding<'a, M> {
    child: Box<dyn Node<M> + 'a>,
    insets: Insets,
    measured: Size,
}

impl<'a, M> Padding<'a, M> {
    /// The same inset on every edge.
    pub fn all(child: impl Element<M> + 'a, inset: i32) -> Self
    where
        M: 'static,
    {
        Padding::new(child, Insets::all(inset))
    }

    /// Independent horizontal and vertical insets.
    pub fn symmetric(child: impl Element<M> + 'a, horizontal: i32, vertical: i32) -> Self
    where
        M: 'static,
    {
        Padding::new(child, Insets::symmetric(horizontal, vertical))
    }

    /// `child` inset by `insets`.
    pub fn new(child: impl Element<M> + 'a, insets: Insets) -> Self
    where
        M: 'static,
    {
        Padding {
            child: Box::new(Element::lower(child)),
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

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Padding<'_, M> {}
impl<M> Element<M> for Padding<'_, M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
