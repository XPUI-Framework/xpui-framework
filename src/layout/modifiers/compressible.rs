//! A view that may report less width than its content takes.

use crate::geometry::{Point, Size};
use crate::layout::{Alignment, UNBOUNDED};
use crate::view::{Element, Interactions, Node, Stacking};

/// A view that reports no wider than it is offered, even when its content
/// is wider: built by [`compressible`](crate::Modifiers::compressible).
///
/// Its parent then keeps to what it offered, as SwiftUI's
/// `.frame(minWidth: 0)` lets a frame do. Content wider than the view is
/// placed at `alignment` across it, hanging off the other edge, and is not
/// clipped: what it gives up should be room the content does not paint, a
/// gap or an empty title. The height is the content's.
pub struct Compressible<V> {
    child: V,
    measured: Size,
    alignment: Alignment,
    /// Caps the height to the offer, at the top, instead of the width.
    vertical: bool,
}

impl<V> Compressible<V> {
    pub(crate) fn new(child: V, alignment: Alignment) -> Self {
        Compressible {
            child,
            measured: Size::ZERO,
            alignment,
            vertical: false,
        }
    }

    /// A view no taller than it is offered, its content at the top and
    /// running off the bottom when it is taller.
    pub(crate) fn vertical(child: V) -> Self {
        Compressible {
            vertical: true,
            ..Compressible::new(child, Alignment::Start)
        }
    }

    /// Where the content starts, from the view's left edge: negative when
    /// the content is wider and not placed at the start.
    fn content_x<M>(&self) -> i32
    where
        V: Node<M>,
    {
        let slack = self.measured.width - self.child.size().width;
        match self.alignment {
            Alignment::Start => 0,
            Alignment::Center => slack / 2,
            Alignment::End => slack,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Compressible<V> {}
impl<V: Node<M>, M> Node<M> for Compressible<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        let content = self.child.size();
        // A negative offer caps at none: `Size::new` clamps at zero.
        let cap = |content: i32, offered: i32| match offered >= UNBOUNDED {
            true => content,
            false => content.min(offered),
        };
        self.measured = match self.vertical {
            true => Size::new(content.width, cap(content.height, available.height)),
            false => Size::new(cap(content.width, available.width), content.height),
        };
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        self.child.render(origin.offset(self.content_x(), 0));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let x = self.content_x();
        self.child.interactions(origin.offset(x, 0), out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Compressible<V> {}
impl<V: Node<M>, M> Element<M> for Compressible<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
