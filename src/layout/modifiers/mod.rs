mod adjustable;
mod back_tap;
mod compressible;
mod decorated;
mod default_focus;
mod described;
mod dialog;
mod fill;
pub(crate) mod fixed_axes;
mod flexible;
mod focus_mark;
mod focus_ring;
mod focused;
mod frame;
mod framed;
mod hidden;
mod max_width;
mod outline;
mod overlay;
mod placed;
mod selected;
mod selection;
mod stroke;
mod tappable;

pub use adjustable::Adjustable;
pub use back_tap::BackTap;
pub use compressible::Compressible;
pub use decorated::{Decorated, Paint};
pub use described::Description;
pub use dialog::ConfirmationDialog;
pub(crate) use fill::Fill;
pub use flexible::Flexible;
pub use focus_mark::FocusMark;
pub(crate) use focus_ring::RING_REACH;
pub use focus_ring::{CONTROL_SPACING, FocusRing};
pub use focused::Focused;
use frame::sealed::FrameSpec;
pub use frame::{BoundedFrame, FixedFrame, Frame, INFINITY, NATURAL, Rest};
pub use framed::Framed;
pub(crate) use hidden::hidden;
pub(crate) use max_width::half_width;
pub use outline::{Bordered, EdgeBordered};
pub(crate) use outline::{claim as claim_outline, end as end_outline};
pub use overlay::Overlay;
pub use selected::{Selected, SelectedIn};
#[cfg(any(test, feature = "testing"))]
pub(crate) use selection::clear_selection_style;
#[cfg(test)]
pub(crate) use selection::set_theme_style;
pub(crate) use selection::{AROUND, mark_behind, mark_over, mark_selected};
pub use selection::{SelectionStyle, SelectionStyled};
pub use stroke::Stroked;
pub(crate) use stroke::line_width;
pub use tappable::Tappable;
pub(crate) use tappable::{tap_only, touch_area};

use alloc::borrow::Cow;

use super::{Alignment, Padding};
use crate::geometry::{Edges, Insets, Rect};
use crate::host::Shape;
use crate::view::engine::Seal;
use crate::view::mapped::{self, Mapped};
use crate::view::{AnyView, InputMask, Node, View};
use crate::widgets::Pen;

/// Chainable modifiers, available on every view.
///
/// Each is the one way to build the wrapper it returns, so what a wrapper
/// holds has always been lowered; the wrappers' own constructors are XPUI's:
///
/// ```compile_fail,E0624
/// # xpui::testing::install();
/// let framed = xpui::modified::Framed::new(xpui::Text::new("-"), xpui::NATURAL.width(4));
/// ```
pub trait Modifiers<M>: View<M> {
    /// Report a touch on this view, or Confirm while it holds focus, as
    /// `message`.
    ///
    /// Up and Down reach it, so a finger and a button produce the same message.
    fn on_tap(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::new(View::lower(self, Seal), message)
    }

    /// Report a touch as `message`: [`on_tap`](Modifiers::on_tap), under
    /// its old name.
    #[deprecated(note = "use `on_tap`, now the same: a tap selects, then acts, on every board")]
    fn on_touch(self, message: M) -> Tappable<impl Node<M>, M> {
        self.on_tap(message)
    }

    /// Make this view one focus stop that Left and Right adjust, sending
    /// `make(value)` for the value the keys move `reading` to.
    ///
    /// The stop covers the whole view; touch is left to what is inside, which
    /// learns as it is walked whether the keys are on it.
    fn adjustable(
        self,
        make: fn(i32) -> M,
        reading: crate::view::Reading,
    ) -> Adjustable<impl Node<M>, M> {
        Adjustable::new(View::lower(self, Seal), make, reading)
    }

    /// Open the screen on this control, rather than its first: the book's
    /// Download, not the More Info before it. SwiftUI's `prefersDefaultFocus`.
    ///
    /// The first focus stop inside is where focus starts when the screen is
    /// first shown; once it moves, the screen keeps it as before. When more
    /// than one view on a screen is marked, the first in the tree wins. It
    /// draws, sizes and declares as this view does.
    fn default_focus(self) -> impl View<M> {
        default_focus::DefaultFocus::new(View::lower(self, Seal))
    }

    /// Act as the Back key when touched, **without** joining the focus order:
    /// the screen is finished, or the dialog that is up is dismissed.
    ///
    /// For a way back drawn for a finger, as a pushed screen's bar leads
    /// with: a key already has Back, so it adds no stop.
    fn on_touch_back(self) -> BackTap<impl Node<M>> {
        BackTap::new(View::lower(self, Seal))
    }

    /// Report a press held past the long-press threshold as `message`, in
    /// addition to an ordinary tap.
    fn on_long_press(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::new(View::lower(self, Seal), message)
            .accepting(InputMask::DEFAULT.union(InputMask::LONG_PRESS))
    }

    /// Report Confirm pressed twice in quick succession, while this view holds
    /// focus, as `message`, in addition to an ordinary tap.
    #[doc = include_str!("double_press.md")]
    fn on_double_press(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::new(View::lower(self, Seal), message)
            .accepting(InputMask::DEFAULT.union(InputMask::DOUBLE_PRESS))
    }

    /// Send `message` when this view comes into sight: SwiftUI's `onAppear`.
    ///
    #[doc = include_str!("appear.md")]
    fn on_appear(self, message: M) -> impl View<M> {
        crate::view::appear::Appear::new(View::lower(self, Seal), message)
    }

    /// Erase this view's type, for collecting views of different shapes.
    fn boxed<'a>(self) -> AnyView<'a, M>
    where
        Self: 'a,
        M: 'a,
    {
        mapped::boxed(self)
    }

    /// Translate this view's messages into another type.
    ///
    #[doc = include_str!("map.md")]
    fn map<P>(self, convert: fn(M) -> P) -> Mapped<impl Node<M>, M, P> {
        mapped::map(self, convert)
    }

    /// Translate this view's messages into another type, handing `context` along.
    ///
    #[doc = include_str!("map_with.md")]
    fn map_with<C, P>(
        self,
        context: C,
        convert: fn(C, M) -> P,
    ) -> Mapped<impl Node<M>, M, P, impl Fn(M) -> P + Copy + 'static>
    where
        C: Copy + 'static,
        M: 'static,
        P: 'static,
    {
        mapped::map_with(self, context, convert)
    }

    /// Absorb the space fixed-size siblings leave along the stacking axis.
    fn flexible(self) -> Flexible<impl Node<M>> {
        Flexible::new(View::lower(self, Seal))
    }

    /// Size this view as SwiftUI's `.frame` does, by a [`Frame`].
    ///
    #[doc = include_str!("frame.md")]
    ///
    /// Anything else is not a frame, and the compiler says what to write:
    ///
    /// ```compile_fail,E0277
    /// use xpui::{Modifiers, Text};
    ///
    /// # xpui::testing::install();
    /// Modifiers::<()>::frame(Text::new("OK"), 42);
    /// ```
    fn frame<F: FrameSpec>(self, frame: F) -> Framed<impl Node<M>, F::Kind> {
        Framed::new(View::lower(self, Seal), frame)
    }

    /// Inset this view: `.padding(8)` on every edge, or
    /// `.padding(Insets { top: 4, ..Insets::ZERO })` by an amount per edge.
    fn padding<'a>(self, insets: impl Into<Insets>) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::new(self, insets.into())
    }

    /// Inset this view by `amount` on `edges` and nothing on the others:
    /// `.padding_edges(Edges::HORIZONTAL, 10)`.
    fn padding_edges<'a>(self, edges: Edges, amount: i32) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::new(self, edges.insets(amount))
    }

    /// Room round this view, outside everything it draws: its outline, its
    /// focus ring, its tap area. It is the same node as
    /// [`padding`](Modifiers::padding), written last; space it adds takes
    /// no taps, and no [`border`](Modifiers::border) reaches past it.
    fn margin<'a>(self, insets: impl Into<Insets>) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::new(self, insets.into())
    }

    /// Room on `edges` of this view, `amount` wide:
    /// [`margin`](Modifiers::margin) on some edges, the same node as
    /// [`padding_edges`](Modifiers::padding_edges).
    fn margin_edges<'a>(self, edges: Edges, amount: i32) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::new(self, edges.insets(amount))
    }

    /// Paint `shape` behind this view, at its bounds: filled in an ink
    /// (`Ink::Black`), outlined (`Paint::Stroke(2, Ink::Black)`), or not at all
    /// (`Paint::None`), so a style chosen at run time is one modifier.
    fn background(self, shape: Shape, paint: impl Into<Paint>) -> Decorated<impl Node<M>> {
        Decorated::painted(View::lower(self, Seal), shape, paint.into())
    }

    /// Outline this view's bounds in a rectangle `width` pixels wide, in
    /// ink; or, on a view with an outline of its own (a group box, a
    /// bordered button, a badge, a `background` drawn with
    /// [`Paint::Stroke`]), draw that outline `width` wide instead, `0` for
    /// none. A padding, a margin, a frame or a stack between them ends its
    /// reach, and the nearest border wins.
    fn border(self, width: i32) -> Bordered<impl Node<M>> {
        Bordered::new(View::lower(self, Seal), width)
    }

    /// Draw a line `width` pixels wide, in ink, inside each of `edges` of
    /// this view's bounds: `.border_edges(Edges::BOTTOM, 1)` underlines it.
    /// The lines are always added; an outline of the view's own is left as
    /// it is.
    fn border_edges(self, edges: Edges, width: i32) -> EdgeBordered<impl Node<M>> {
        EdgeBordered::new(View::lower(self, Seal), edges, width)
    }

    /// Draw this view's lines `width` pixels wide where they set no width
    /// of their own: a [`Path`](crate::Path) with no
    /// [`stroke`](crate::Path::stroke), a bar button's glyph. Where none is
    /// set, the theme's [`Stroke`](crate::host::ThemeMetric::Stroke) is in
    /// force; the nearest `line_width` wins. Shapes, outlines and borders
    /// keep the widths they name.
    fn line_width(self, width: i32) -> Stroked<impl Node<M>> {
        Stroked::new(View::lower(self, Seal), width)
    }

    /// Lay `view` over this one, centred and offered this one's size: a
    /// badge on an icon, a figure on a ring. This view decides the size. To
    /// put a dialog over a whole screen, use
    /// [`NavigationScreen::cover`](crate::NavigationScreen::cover).
    fn overlay<O: View<M>>(self, view: O) -> Overlay<impl Node<M>, impl Node<M>> {
        Overlay::new(View::lower(self, Seal), View::lower(view, Seal))
    }

    /// Report this view for tests (the `inspect` feature) as `description` says;
    /// without the feature the view is left as it was.
    #[cfg(feature = "inspect")]
    #[inline(always)]
    fn describe(self, description: Description) -> impl View<M> {
        described::Described::new(View::lower(self, Seal), description)
    }

    /// Report this view for tests (the `inspect` feature is off: nothing).
    #[cfg(not(feature = "inspect"))]
    #[inline(always)]
    fn describe(self, description: Description) -> impl View<M> {
        let _ = description;
        self
    }

    /// Report no wider than offered, even when the content is wider, placed
    /// at `alignment` across that width: a row that gives up its gap
    /// before it pushes past its parent.
    fn compressible(self, alignment: Alignment) -> Compressible<impl Node<M>> {
        Compressible::new(View::lower(self, Seal), alignment)
    }

    /// Lay `view` behind this one, offered this one's size: a background
    /// drawn of its own, a plaque.
    fn background_view<B: View<M>>(self, view: B) -> Overlay<impl Node<M>, impl Node<M>> {
        Overlay::new(View::lower(self, Seal), View::lower(view, Seal)).behind()
    }

    /// Paint `look` in this view's place while something inside it holds
    /// the key focus: a card inverted when it is the one Confirm would open.
    #[doc = include_str!("when_focused.md")]
    fn when_focused<L: View<M>>(self, look: L) -> Focused<impl Node<M>, impl Node<M>> {
        Focused::new(View::lower(self, Seal), View::lower(look, Seal))
    }

    /// Mark this view while something inside it holds the key focus, in the
    /// selection style in force: the highlight unless one is set.
    fn focus_ring(self) -> FocusRing<impl Node<M>> {
        FocusRing::new(View::lower(self, Seal))
    }

    /// Mark every selection in this view, focus rings, buttons and tabs
    /// alike, in `style` rather than the theme's: at a screen's root, the
    /// whole screen's.
    fn selection_style(self, style: SelectionStyle) -> SelectionStyled<impl Node<M>> {
        SelectionStyled::new(View::lower(self, Seal), style)
    }

    /// Mark this view in the selection style in force while `selected`: the
    /// app's selection, shown on every board, not the key focus.
    fn selected(self, selected: bool) -> Selected<impl Node<M>> {
        Selected::new(View::lower(self, Seal), selected)
    }

    /// Mark this view in `style` while `selected`, on every board, leaving
    /// the style in force round it as it is.
    fn selected_in(self, selected: bool, style: SelectionStyle) -> SelectedIn<impl Node<M>> {
        SelectedIn::new(View::lower(self, Seal), selected, style)
    }

    /// Call `draw(bounds, focused)` over this view as it paints, `focused`
    /// while something inside it holds the key focus: a mark of its own.
    fn focus_mark<F: Fn(&Pen, Rect, bool)>(self, draw: F) -> FocusMark<impl Node<M>, F> {
        FocusMark::new(View::lower(self, Seal), draw)
    }

    /// Show this view only while `condition` holds: when it does not, the
    /// view and its space go, as a plain `if` in a body would leave it out,
    /// kept in the chain: `element.border(1).visible(shown)`.
    ///
    #[doc = include_str!("visible.md")]
    fn visible(self, condition: bool) -> Option<Self> {
        condition.then_some(self)
    }

    /// Lay a confirmation dialog over this view while `presented` holds: a
    /// choice sends `on_select(index)`, and Back or a tap outside it sends
    /// `on_dismiss`.
    fn confirmation_dialog<'a, S: Into<Cow<'a, str>>>(
        self,
        presented: bool,
        title: impl Into<Cow<'a, str>>,
        choices: impl IntoIterator<Item = S>,
        on_select: fn(usize) -> M,
        on_dismiss: M,
    ) -> ConfirmationDialog<'a, Self, M>
    where
        M: Clone,
    {
        ConfirmationDialog::new(self, presented, title, choices, on_select, on_dismiss)
    }
}

impl<M, E: View<M>> Modifiers<M> for E {}

#[cfg(test)]
mod tests;
