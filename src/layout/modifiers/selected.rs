//! A view the app has selected, marked in the style in force.

use crate::geometry::{Point, Rect, Size};
use crate::host::Shape;
use crate::view::{Interactions, Node, Stacking, View};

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

/// Marks a view at `bounds` while `selected`, in `style` or else the style
/// in force: behind it when `behind`, else over it. Not generic, so the
/// marking is linked once, not once per child type.
#[inline(never)]
fn mark(selected: bool, style: Option<&SelectionStyle>, bounds: Rect, behind: bool) {
    if !selected {
        return;
    }
    if !behind {
        crate::describe!("selected", bounds, "");
    }
    match style {
        Some(style) => style.draw(bounds, Shape::Rect, AROUND, behind, false),
        None => mark_selected(bounds, Shape::Rect, AROUND, behind),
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
        mark(self.selected, None, bounds, true);
        self.child.render(origin);
        mark(self.selected, None, bounds, false);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for Selected<V> {
    crate::view::primitive!(M);
}

/// A view marked in a style of its own while the app says it is selected,
/// whatever style is in force round it.
///
/// Built by [`selected_in`](crate::Modifiers::selected_in). As
/// [`Selected`], on every board, but the style travels with the view: the
/// style in force, and with it the focus of the buttons and controls round
/// it, is left as it is, and nothing is set while the child paints.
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
        mark(self.selected, Some(&self.style), bounds, true);
        self.child.render(origin);
        mark(self.selected, Some(&self.style), bounds, false);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for SelectedIn<V> {
    crate::view::primitive!(M);
}
