//! How a selection is marked: one style every component that shows a
//! selection draws with, set for the whole app or for part of a screen.
//!
//! An app that never sets one keeps the ring and links none of this: the
//! style lives in atomics nothing writes, so the compiler reads them as "no
//! style" and drops the rest.

use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Element, Interactions, Node, Stacking};

use super::focus_ring::{RING_REACH, draw_ring};

mod storage;

/// How a selected or focused view is marked: a fill behind it, an outline
/// over it, both, or nothing.
///
/// Start from [`ring`](SelectionStyle::ring), [`filled`](SelectionStyle::filled)
/// or [`none`](SelectionStyle::none) and change what differs. The mark
/// follows the view's shape, or [`shape`](SelectionStyle::shape), round its
/// bounds grown by [`offset`](SelectionStyle::offset). It never reaches more
/// than 7 pixels outside them, the room a layout keeps round a control, so
/// it stays 2 pixels clear of any rule. Set it for the whole app with
/// [`set_selection_style`], or for part of a screen with
/// [`selection_style`](crate::Modifiers::selection_style).
///
/// ```rust
/// # use xpui::{Ink, SelectionStyle, Shape};
/// // A grey band behind the selected row.
/// let band = SelectionStyle::filled(Ink::Grey);
/// // A frame 5 pixels wide inside a cell's bounds.
/// let frame = SelectionStyle::none().stroke(5, Ink::Black).shape(Shape::Rect);
/// # let _ = (band, frame);
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SelectionStyle {
    /// `None` follows the view's own shape.
    shape: Option<Shape>,
    /// Filled behind the view.
    fill: Option<Ink>,
    /// The outline's width, 0 for none, and ink, drawn over the view.
    stroke: (i32, Ink),
    /// Each outer edge's distance outside the view's bounds; negative, inside.
    offset: Insets,
}

impl SelectionStyle {
    /// No mark at all: for a view that draws its own with
    /// [`focus_mark`](crate::Modifiers::focus_mark), or a start to add a fill
    /// or a stroke to.
    pub const fn none() -> Self {
        SelectionStyle {
            shape: None,
            fill: None,
            stroke: (0, Ink::Black),
            offset: Insets::ZERO,
        }
    }

    /// The focus ring: 3 pixels of ink, 4 pixels outside the view, following
    /// its shape. The default.
    pub const fn ring() -> Self {
        SelectionStyle::none()
            .stroke(3, Ink::Black)
            .offset(RING_REACH)
    }

    /// `ink` filled behind the view, over its bounds, with no outline.
    pub const fn filled(ink: Ink) -> Self {
        SelectionStyle::none().fill(ink)
    }

    /// `ink` filled behind the view.
    pub const fn fill(mut self, ink: Ink) -> Self {
        self.fill = Some(ink);
        self
    }

    /// Nothing filled behind the view.
    pub const fn no_fill(mut self) -> Self {
        self.fill = None;
        self
    }

    /// An outline `width` pixels wide in `ink`, inside the mark's edge, over
    /// the view; 0 wide, none.
    pub const fn stroke(mut self, width: i32, ink: Ink) -> Self {
        self.stroke = (if width > 0 { width } else { 0 }, ink);
        self
    }

    /// No outline.
    pub const fn no_stroke(mut self) -> Self {
        self.stroke.0 = 0;
        self
    }

    /// The mark in `shape`, whatever the view's own.
    pub const fn shape(mut self, shape: Shape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// The mark's outer edge `offset` pixels outside the view's bounds on
    /// every side; negative, inside them. At most 7.
    pub const fn offset(self, offset: i32) -> Self {
        self.offset_edges(Insets::all(offset))
    }

    /// The mark's outer edge `edges` outside the view's bounds, side by
    /// side; negative, inside them. At most 7 on any side.
    pub const fn offset_edges(mut self, edges: Insets) -> Self {
        self.offset = edges;
        self
    }

    /// How far the mark grows on each side, reaching at most `reach`.
    fn grow(&self, reach: Insets) -> Insets {
        let side = |offset: i32, reach: i32| offset.min(RING_REACH).min(reach);
        Insets {
            top: side(self.offset.top, reach.top),
            right: side(self.offset.right, reach.right),
            bottom: side(self.offset.bottom, reach.bottom),
            left: side(self.offset.left, reach.left),
        }
    }

    /// Draws the mark round `bounds`, for a view shaped `own`, reaching at
    /// most `reach` outside it: the fill when `behind`, before the view
    /// paints, else the outline, after it. Out of line: one copy serves
    /// every component.
    #[inline(never)]
    pub(crate) fn draw(&self, bounds: Rect, own: Shape, reach: Insets, behind: bool) {
        let grow = self.grow(reach);
        let rect = Rect::new(
            bounds.x() - grow.left,
            bounds.y() - grow.top,
            (bounds.width() + grow.horizontal()).max(0),
            (bounds.height() + grow.vertical()).max(0),
        );
        let shape = match self.shape.unwrap_or(own) {
            Shape::Rounded(radius) => {
                // Grown with its furthest edge: a mark kept off a rule on
                // one side keeps the view's curve.
                let most = grow.top.max(grow.right).max(grow.bottom).max(grow.left);
                Shape::Rounded((radius + most).max(0))
            }
            other => other,
        };
        match (behind, self.fill, self.stroke) {
            (true, Some(ink), _) => Renderer::fill_shape(rect, shape, ink),
            (false, _, (width, ink)) => {
                describe_mark(rect, self, grow);
                if width > 0 {
                    Renderer::stroke_shape(rect, shape, width, ink);
                }
            }
            _ => {}
        }
    }
}

impl Default for SelectionStyle {
    fn default() -> Self {
        SelectionStyle::ring()
    }
}

/// Reports a mark drawn at `rect` in `style`, grown by `grow`: kind
/// `selection`, with its `fill` and `stroke` inks (`none` for none), `width`
/// and `offset`, as drawn: one number, or top, right, bottom and left.
#[cfg(feature = "inspect")]
fn describe_mark(rect: Rect, style: &SelectionStyle, grow: Insets) {
    use crate::host::inspect::Num;
    let ink = |ink: Option<Ink>| match ink {
        None => "none",
        Some(Ink::Black) => "black",
        Some(Ink::White) => "white",
        Some(Ink::Grey) => "grey",
    };
    let (width, stroke) = style.stroke;
    let offset = match grow == Insets::all(grow.top) {
        true => crate::join!(grow.top),
        false => crate::join!(grow.top, ",", grow.right, ",", grow.bottom, ",", grow.left),
    };
    crate::describe!("selection", rect, "", "fill" => ink(style.fill),
        "stroke" => ink((width > 0).then_some(stroke)),
        "width" => Num::new(width).as_str(), "offset" => offset.as_str());
}

#[cfg(not(feature = "inspect"))]
fn describe_mark(_: Rect, _: &SelectionStyle, _: Insets) {}

/// Makes `style` the mark of every selection in the app, from the next
/// frame.
///
/// The focus of every control, ring, tab and button that shows one, and
/// every [`selected`](crate::Modifiers::selected) view and grid cursor.
pub fn set_selection_style(style: SelectionStyle) {
    storage::set(Some(style));
}

/// Forgets the app's style, for a test starting afresh.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn clear_selection_style() {
    storage::set(None);
}

/// The room a layout keeps round a control, on every side.
pub(crate) const AROUND: Insets = Insets::all(RING_REACH);

/// The fill of the style in force behind a view at `bounds` shaped `own`,
/// before it paints, reaching at most `reach`: nothing for the ring.
pub(crate) fn mark_behind(bounds: Rect, own: Shape, reach: Insets) {
    if let Some(style) = storage::get() {
        style.draw(bounds, own, reach, true);
    }
}

/// The outline of the style in force over a focused view at `bounds` shaped
/// `own`, after it paints: the ring, within `reach`, unless a style is set.
pub(crate) fn mark_over(bounds: Rect, own: Shape, reach: Insets) {
    match storage::get() {
        Some(style) => style.draw(bounds, own, reach, false),
        None => draw_ring(bounds, own, reach),
    }
}

/// The style in force round something the app selected, at `bounds` shaped
/// `own`, reaching at most `reach`: behind it when `behind`, else over it.
/// The ring keeps within `reach` too, unlike a focus ring's.
pub(crate) fn mark_selected(bounds: Rect, own: Shape, reach: Insets, behind: bool) {
    let style = storage::get().unwrap_or_default();
    style.draw(bounds, own, reach, behind);
}

/// A view whose selections, and those of everything inside it, are marked
/// in a style of its own.
///
/// Built by [`selection_style`](crate::Modifiers::selection_style). It sets
/// the style while its child paints, and puts the app's back after.
pub struct SelectionStyled<V> {
    child: V,
    style: SelectionStyle,
}

impl<V> SelectionStyled<V> {
    /// `child`, its selections marked in `style`.
    pub(crate) fn new(child: V, style: SelectionStyle) -> Self {
        SelectionStyled { child, style }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for SelectionStyled<V> {}
impl<V: Node<M>, M> Node<M> for SelectionStyled<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let outer = storage::get();
        storage::set(Some(self.style));
        self.child.render(origin);
        storage::set(outer);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for SelectionStyled<V> {}
impl<V: Node<M>, M> Element<M> for SelectionStyled<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests;
