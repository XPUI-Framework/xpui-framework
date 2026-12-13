//! How a selection is marked: one style every component that shows a
//! selection draws with, the theme's unless part of a screen sets its own.

use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape, Surface, ThemeMetric};
use crate::view::{Interactions, Node, Stacking, View};

use super::focus_ring::RING_REACH;

mod storage;

/// How a selected or focused view is marked: a fill behind it, an outline
/// over it, both, or nothing.
///
/// Start from [`highlight`](SelectionStyle::highlight), the default,
/// [`ring`](SelectionStyle::ring), [`filled`](SelectionStyle::filled) or
/// [`none`](SelectionStyle::none) and change what differs. The mark follows
/// the view's shape, or [`shape`](SelectionStyle::shape), round its bounds
/// grown by [`offset`](SelectionStyle::offset), at most 7 pixels, so it
/// stays 2 pixels clear of any rule. Behind a view solid in ink, a fill goes
/// those 7 pixels round it, where the ring would be.
///
/// In force, nearest first: a [`selection_style`](crate::Modifiers::selection_style)
/// round the view, [`App::selection_style`](crate::App::selection_style),
/// the theme's [`ThemeMetric::Selection`], the highlight.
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

    /// The highlight, the default: [`Ink::LightGrey`] filled behind the
    /// view, over its bounds and in its shape, with no outline, its content
    /// black on top.
    pub const fn highlight() -> Self {
        SelectionStyle::filled(Ink::LightGrey)
    }

    /// The focus ring: 3 pixels of ink, 4 pixels outside the view, following
    /// its shape.
    pub const fn ring() -> Self {
        SelectionStyle::none()
            .stroke(3, Ink::Black)
            .offset(Insets::all(RING_REACH))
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

    /// The mark's outer edge `offset` outside the view's bounds, side by
    /// side: `Insets::all(2)` is 2 pixels on every side; negative, inside
    /// them. At most 7 on any side.
    pub const fn offset(mut self, offset: Insets) -> Self {
        self.offset = offset;
        self
    }

    /// How far a mark `offset` out grows on each side, reaching at most
    /// `reach`.
    fn grow(offset: Insets, reach: Insets) -> Insets {
        let side = |offset: i32, reach: i32| offset.min(RING_REACH).min(reach);
        Insets {
            top: side(offset.top, reach.top),
            right: side(offset.right, reach.right),
            bottom: side(offset.bottom, reach.bottom),
            left: side(offset.left, reach.left),
        }
    }

    /// Draws the mark round `bounds`, for a view shaped `own`, reaching at
    /// most `reach` outside it: the fill when `behind`, before the view
    /// paints, else the outline, after it. A fill behind a `solid` view
    /// reaches as far as the ring would. Out of line: one copy serves every
    /// component.
    #[inline(never)]
    pub(crate) fn draw(&self, bounds: Rect, own: Shape, reach: Insets, behind: bool, solid: bool) {
        let (rect, shape) = self.place(bounds, own, reach, behind && solid);
        match (behind, self.fill, self.stroke) {
            (true, Some(ink), _) => Renderer::fill_shape(rect, shape, ink),
            (false, _, (width, ink)) => {
                // Grown as `place` grew it; read only by a report.
                describe_mark(rect, self, SelectionStyle::grow(self.offset, reach));
                if width > 0 {
                    Renderer::stroke_shape(rect, shape, width, ink);
                }
            }
            _ => {}
        }
    }

    /// Where the mark round `bounds` goes, for a view shaped `own`, reaching
    /// at most `reach`, as far as the ring would round a `solid` view: its
    /// rect and its shape. Apart from the drawing, so a canvas a backend
    /// hands in shares it with the installed host.
    #[inline(never)]
    fn place(&self, bounds: Rect, own: Shape, reach: Insets, solid: bool) -> (Rect, Shape) {
        let offset = match solid {
            true => AROUND,
            false => self.offset,
        };
        let grow = SelectionStyle::grow(offset, reach);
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
        (rect, shape)
    }
}

impl SelectionStyle {
    // Out of line: reading the style unpacks two words, once for every caller.
    /// The style in force: the nearest
    /// [`selection_style`](crate::Modifiers::selection_style) round what is
    /// painting, else [`App::selection_style`](crate::App::selection_style),
    /// else the theme's, else the highlight. For a backend that draws a
    /// selection of its own, such as a list row, in the app's style.
    ///
    #[doc = include_str!("selection/drawing.md")]
    #[inline(never)]
    pub fn current() -> SelectionStyle {
        storage::get().unwrap_or_default()
    }

    /// This style's fill on `canvas`, behind a selected view at `bounds`
    /// shaped `shape`, before the view paints; nothing for a style with no
    /// fill. The mark grows by the style's offset, at most 7 pixels.
    #[doc = include_str!("selection/background.md")]
    pub fn draw_background(&self, canvas: &(impl Surface + ?Sized), bounds: Rect, shape: Shape) {
        if let Some(ink) = self.fill {
            let (rect, shape) = self.place(bounds, shape, AROUND, false);
            canvas.fill_shape(rect, shape, ink);
        }
    }

    /// This style's outline on `canvas`, over a selected view at `bounds`
    /// shaped `shape`, after the view paints; nothing for a style with no
    /// outline, the highlight among them. Reports nothing: what a backend
    /// draws is its own.
    #[doc = include_str!("selection/overlay.md")]
    pub fn draw_overlay(&self, canvas: &(impl Surface + ?Sized), bounds: Rect, shape: Shape) {
        let (width, ink) = self.stroke;
        if width > 0 {
            let (rect, shape) = self.place(bounds, shape, AROUND, false);
            canvas.stroke_shape(rect, shape, width, ink);
        }
    }
}

impl SelectionStyle {
    /// What a theme answers for `metric` to make this its style:
    /// [`Selection`](ThemeMetric::Selection) and
    /// [`SelectionOffset`](ThemeMetric::SelectionOffset) carry it between
    /// them, and every other metric is 0. A theme that answers 0 for both
    /// keeps the highlight.
    ///
    /// ```rust
    /// # use xpui::{Ink, SelectionStyle, ThemeMetric};
    /// // A theme that marks a selection with a grey band.
    /// const BAND: SelectionStyle = SelectionStyle::filled(Ink::Grey);
    /// fn metric(metric: ThemeMetric) -> i32 {
    ///     match metric {
    ///         ThemeMetric::Selection | ThemeMetric::SelectionOffset => BAND.metric(metric),
    ///         // ...the theme's other answers.
    ///         _ => 0,
    ///     }
    /// }
    /// # assert_ne!(metric(ThemeMetric::Selection), 0);
    /// ```
    pub fn metric(self, metric: ThemeMetric) -> i32 {
        let [mark, offset] = storage::pack(Some(self));
        match metric {
            ThemeMetric::Selection => mark as i32,
            ThemeMetric::SelectionOffset => offset as i32,
            _ => 0,
        }
    }
}

impl Default for SelectionStyle {
    fn default() -> Self {
        SelectionStyle::highlight()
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
        Some(Ink::LightGrey) => "light-grey",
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

/// Forgets a style a test left set mid-frame, for a test starting afresh.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn clear_selection_style() {
    storage::set(None);
}

/// Makes the fake theme answer `style`, for a test of a theme's style.
#[cfg(test)]
pub(crate) fn set_theme_style(style: SelectionStyle) {
    for metric in [ThemeMetric::Selection, ThemeMetric::SelectionOffset] {
        crate::testing::set_metric(metric, style.metric(metric));
    }
}

/// The room a layout keeps round a control, on every side.
pub(crate) const AROUND: Insets = Insets::all(RING_REACH);

/// The fill of the style in force behind a view at `bounds` shaped `own`,
/// before it paints, reaching at most `reach`, and round it when the view
/// is `solid`: the highlight unless a style is set.
pub(crate) fn mark_behind(bounds: Rect, own: Shape, reach: Insets, solid: bool) {
    let style = storage::get().unwrap_or_default();
    style.draw(bounds, own, reach, true, solid);
}

/// The outline of the style set over a focused view at `bounds` shaped
/// `own`, after it paints, within `reach`: nothing unless one is set, as
/// the highlight has none, and the mark reported only then.
pub(crate) fn mark_over(bounds: Rect, own: Shape, reach: Insets) {
    if let Some(style) = storage::get() {
        style.draw(bounds, own, reach, false, false);
    }
}

/// The style in force round something the app selected, at `bounds` shaped
/// `own`, reaching at most `reach`: behind it when `behind`, else over it.
pub(crate) fn mark_selected(bounds: Rect, own: Shape, reach: Insets, behind: bool) {
    let style = storage::get().unwrap_or_default();
    style.draw(bounds, own, reach, behind, false);
}

impl crate::App {
    /// Marks every selection in the app in `style`, unless part of a screen
    /// sets its own: the ring, say, for an app that keeps it. Without this,
    /// the theme's style, the highlight unless it answers another.
    ///
    /// ```rust
    /// # use xpui::{App, SelectionStyle, Screen, Text, View};
    /// # struct Shelf;
    /// # impl Screen for Shelf {
    /// #     type Message = ();
    /// #     fn body(&self) -> impl View<()> { Text::new("Shelf") }
    /// #     fn update(&mut self, _message: ()) {}
    /// # }
    /// # xpui::testing::install();
    /// let app = App::new(Shelf).selection_style(SelectionStyle::ring());
    /// # let _ = app;
    /// ```
    pub fn selection_style(self, style: SelectionStyle) -> Self {
        storage::set(Some(style));
        self
    }
}

/// A view whose selections, and those of everything inside it, are marked
/// in a style of its own.
///
/// Built by [`selection_style`](crate::Modifiers::selection_style). It sets
/// the style while its child paints, and puts the one round it back after.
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
        let outer = storage::set(Some(self.style));
        self.child.render(origin);
        storage::restore(outer);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for SelectionStyled<V> {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests;
