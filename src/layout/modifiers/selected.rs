//! A view the app has selected, marked in the style in force.

use crate::geometry::{Point, Rect, Size};
use crate::host::Shape;
use crate::view::{Element, Interactions, Node, Stacking};

use super::selection::{AROUND, SelectionStyle, mark_selected};

/// A view marked while the app says it is selected: a fill behind it, an
/// outline over it, in the [`SelectionStyle`](crate::SelectionStyle) in force.
///
/// Built by [`selected`](crate::Modifiers::selected). The selection is the
/// app's state, not the key focus, so it shows on every board, one without
/// keys too: the current row of a launcher, say, that a tap or a key moves.
/// The mark follows a rect unless the style names a shape, and reaches no
/// more than 7 pixels outside the view.
///
/// ```rust
/// # use xpui::{Ink, Modifiers, SelectionStyle, Text};
/// # xpui::testing::install();
/// # let current = true;
/// Modifiers::<()>::padding(Text::new("Recents"), 8)
///     .selected(current)
///     .selection_style(SelectionStyle::filled(Ink::Grey));
/// ```
pub struct Selected<V> {
    child: V,
    selected: bool,
}

impl<V> Selected<V> {
    /// `child`, marked while `selected`.
    pub(crate) fn new(child: V, selected: bool) -> Self {
        Selected { child, selected }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Selected<V> {}
impl<V: Node<M>, M> Node<M> for Selected<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.child.size(),
        };
        if self.selected {
            mark_selected(bounds, Shape::Rect, AROUND, true);
        }
        self.child.render(origin);
        if self.selected {
            crate::describe!("selected", bounds, "");
            mark_selected(bounds, Shape::Rect, AROUND, false);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Selected<V> {}
impl<V: Node<M>, M> Element<M> for Selected<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

/// A view marked in a style of its own while the app says it is selected,
/// whatever style is in force round it.
///
/// Built by [`selected_in`](crate::Modifiers::selected_in). As
/// [`Selected`], on every board, but the style travels with the view: the
/// app's style, and with it the focus of the buttons and controls round it,
/// is left as it is, and nothing is set while the child paints.
///
/// ```rust
/// # use xpui::{Ink, Modifiers, SelectionStyle, Text};
/// # xpui::testing::install();
/// # let current = true;
/// // A grey band behind the current row; a button's focus keeps its ring.
/// Modifiers::<()>::padding(Text::new("Recents"), 8)
///     .selected_in(current, SelectionStyle::filled(Ink::Grey));
/// ```
pub struct SelectedIn<V> {
    child: V,
    selected: bool,
    style: SelectionStyle,
}

impl<V> SelectedIn<V> {
    /// `child`, marked in `style` while `selected`.
    pub(crate) fn new(child: V, selected: bool, style: SelectionStyle) -> Self {
        SelectedIn {
            child,
            selected,
            style,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for SelectedIn<V> {}
impl<V: Node<M>, M> Node<M> for SelectedIn<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.child.size(),
        };
        if self.selected {
            self.style.draw(bounds, Shape::Rect, AROUND, true);
        }
        self.child.render(origin);
        if self.selected {
            crate::describe!("selected", bounds, "");
            self.style.draw(bounds, Shape::Rect, AROUND, false);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for SelectedIn<V> {}
impl<V: Node<M>, M> Element<M> for SelectedIn<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
