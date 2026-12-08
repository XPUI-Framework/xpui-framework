//! A view that looks different while it holds the key focus.

use crate::geometry::{Point, Size};
use crate::view::{Element, Interactions, Node, Stacking};

/// A view and the look it takes while something inside it holds the key
/// focus: built by [`when_focused`](crate::Modifiers::when_focused).
///
/// Both are built with the body, and the choice is made as the frame is
/// painted, once focus is known: a body never asks whether it is focused.
/// The view declares the taps and decides the size; the look is offered that
/// size and painted in its place, so focus never moves the layout.
pub struct Focused<V, L> {
    view: V,
    look: L,
    focused: bool,
}

impl<V, L> Focused<V, L> {
    /// `view`, painted as `look` while it holds the focus.
    pub(crate) fn new(view: V, look: L) -> Self {
        Focused {
            view,
            look,
            focused: false,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, L: Node<M>, M> crate::view::engine::ANode<M> for Focused<V, L> {}
impl<V: Node<M>, L: Node<M>, M> Node<M> for Focused<V, L> {
    fn measure(&mut self, available: Size) {
        self.view.measure(available);
        self.look.measure(self.view.size());
    }

    fn size(&self) -> Size {
        self.view.size()
    }

    fn render(&self, origin: Point) {
        match self.focused {
            true => self.look.render(origin),
            false => self.view.render(origin),
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        self.view.interactions(origin, out);
        self.focused = out.focus_within(before);
    }

    fn stacking(&self) -> Stacking {
        self.view.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, L: Node<M>, M> crate::view::engine::AnElement<M> for Focused<V, L> {}
impl<V: Node<M>, L: Node<M>, M> Element<M> for Focused<V, L> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
