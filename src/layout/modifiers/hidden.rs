//! A view that keeps its space but shows nothing.

use crate::geometry::{Point, Size};
use crate::view::{Element, Interactions, Node, Stacking};

/// A view that, while hidden, keeps its place in the layout but draws and
/// declares nothing.
///
/// Built by [`hidden_if`](crate::Modifiers::hidden_if). Unlike leaving the
/// view out, nothing around it moves when it comes and goes, which on
/// e-paper is the difference between a repaint of one control and of the
/// whole row.
///
/// ```rust
/// # use xpui::{Modifiers, Text};
/// # xpui::testing::install();
/// # let solved = false;
/// Modifiers::<()>::hidden_if(Text::new("Solved!"), !solved);
/// ```
pub struct Hidden<V> {
    child: V,
    hidden: bool,
}

impl<V> Hidden<V> {
    /// `child`, hidden while `hidden` holds.
    pub(crate) fn new(child: V, hidden: bool) -> Self {
        Hidden { child, hidden }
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

    fn render(&self, origin: Point) {
        if !self.hidden {
            self.child.render(origin);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if !self.hidden {
            self.child.interactions(origin, out);
        }
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Hidden<V> {}
impl<V: Node<M>, M> Element<M> for Hidden<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
