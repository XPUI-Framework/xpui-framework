//! Wrappers that add behaviour to any view.
//!
//! All are reached through the [`Modifiers`] extension trait rather than
//! constructed directly, so a tree reads as a chain:
//!
//! ```rust
//! # use xpui::{Modifiers, Reading, Slider, Text};
//! # #[derive(Clone, Copy)]
//! # enum Msg { Decrement }
//! # xpui::testing::install();
//! # let (row, value) = (44, 40);
//! // `Text` and `Slider` are views for more than one message type, so a chain
//! // starting at one has to say which is meant. Inside a tree it never comes
//! // up: the stack knows its own and passes it down.
//! Modifiers::<Msg>::frame(Text::new("-"), row, row).on_tap(Msg::Decrement);
//! Slider::<Msg>::new(Reading { value, max: 100 }).flexible();
//! ```

mod adjustable;
mod back_tap;
mod compressible;
mod decorated;
mod described;
mod dialog;
mod flexible;
mod focus_mark;
mod focus_ring;
mod focused;
mod frame;
mod frame_bounds;
mod hidden;
mod max_width;
mod overlay;
mod padding_centred;
mod padding_fraction;
mod placed;
mod selected;
mod selection;
mod tappable;

pub use adjustable::Adjustable;
pub use back_tap::BackTap;
pub use compressible::Compressible;
pub use decorated::{Decorated, Paint};
pub use described::Report;
pub use dialog::ConfirmationDialog;
pub use flexible::Flexible;
pub use focus_mark::FocusMark;
pub use focus_ring::CONTROL_SPACING;
pub use focus_ring::FocusRing;
pub(crate) use focus_ring::RING_REACH;
pub use focused::Focused;
pub use frame::Frame;
pub use frame_bounds::{FrameFill, FrameMin};
pub use hidden::Hidden;
pub use max_width::MaxWidth;
pub use overlay::Overlay;
pub use padding_centred::PaddingCentred;
pub use padding_fraction::PaddingFraction;
pub use selected::{Selected, SelectedIn};
#[cfg(any(test, feature = "testing"))]
pub(crate) use selection::clear_selection_style;
pub(crate) use selection::mark_selected;
pub use selection::{SelectionStyle, SelectionStyled, set_selection_style};
pub use tappable::Tappable;
pub(crate) use tappable::touch_area;

use alloc::string::String;

use super::{Alignment, Alignment2D, Padding};
use crate::geometry::{Insets, Rect};
use crate::host::Shape;
use crate::view::{Element, InputMask, Node};
use crate::widgets::Pen;

/// Chainable modifiers, available on every view.
///
/// Each is the one way to build the wrapper it returns, so what a wrapper
/// holds has always been lowered; the wrappers' own constructors are XPUI's:
///
/// ```compile_fail,E0624
/// # xpui::testing::install();
/// let framed = xpui::Frame::new(xpui::Text::new("-"));
/// ```
pub trait Modifiers<M>: Element<M> {
    /// Report a touch on this view, or Confirm while it holds focus, as
    /// `message`.
    ///
    /// Up and Down reach it, so a finger and a button produce the same message.
    fn on_tap(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::new(Element::lower(self), message)
    }

    /// Report a touch as `message`, **without** joining the focus order.
    ///
    /// For controls that are meant for a finger and would otherwise add a stop
    /// that buttons have no way to activate.
    fn on_touch(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::masked(Element::lower(self), message, InputMask::TAP)
    }

    /// Make this view one focus stop that Left and Right adjust, sending
    /// `make(value)` for the value the keys move `reading` to.
    ///
    /// The stop covers the whole view; touch is left to what is inside, which
    /// reads [`Interactions::parent_focused`](crate::Interactions::parent_focused)
    /// to learn whether the keys are on it.
    fn adjustable(
        self,
        make: fn(i32) -> M,
        reading: crate::view::Reading,
    ) -> Adjustable<impl Node<M>, M> {
        Adjustable::new(Element::lower(self), make, reading)
    }

    /// Act as the Back key when touched, **without** joining the focus order:
    /// the screen is finished, or the dialog that is up is dismissed.
    ///
    /// For a way back drawn for a finger, as a pushed screen's bar leads
    /// with: a key already has Back, so it adds no stop.
    fn on_touch_back(self) -> BackTap<impl Node<M>> {
        BackTap::new(Element::lower(self))
    }

    /// Report a press held past the long-press threshold as `message`, in
    /// addition to an ordinary tap.
    fn on_long_press(self, message: M) -> Tappable<impl Node<M>, M> {
        Tappable::new(Element::lower(self), message)
            .accepting(InputMask::DEFAULT.union(InputMask::LONG_PRESS))
    }

    /// Absorb the space fixed-size siblings leave along the stacking axis.
    fn flexible(self) -> Flexible<impl Node<M>> {
        Flexible::new(Element::lower(self))
    }

    /// Fix this view's size, centring it in the frame; an axis of zero or less
    /// stays natural.
    fn frame(self, width: i32, height: i32) -> Frame<impl Node<M>> {
        Frame::new(Element::lower(self)).width(width).height(height)
    }

    /// Fix this view's size, placing it in the frame by `alignment`; an axis
    /// of zero or less stays natural.
    fn frame_aligned(self, width: i32, height: i32, alignment: Alignment2D) -> Frame<impl Node<M>> {
        Frame::new(Element::lower(self))
            .width(width)
            .height(height)
            .align(alignment)
    }

    /// Offer this view at most `width` pixels across.
    fn max_width(self, width: i32) -> MaxWidth<impl Node<M>> {
        MaxWidth::new(Element::lower(self), width)
    }

    /// Offer this view at most `numerator / denominator` of the width it is
    /// offered, rounded down: a value beside its label, at most half the row.
    fn max_width_share(self, numerator: i32, denominator: i32) -> MaxWidth<impl Node<M>> {
        MaxWidth::share(Element::lower(self), numerator, denominator)
    }

    /// Inset this view by `inset` pixels on every side.
    fn padding<'a>(self, inset: i32) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::all(self, inset)
    }

    /// Inset this view by `insets`, one per side.
    fn padding_edges<'a>(self, insets: Insets) -> Padding<'a, M>
    where
        Self: 'a,
        M: 'static,
    {
        Padding::new(self, insets)
    }

    /// Inset this view by at least `insets`, centred left to right in what
    /// it is offered as far as they allow: labels hanging off one side keep
    /// their room without pushing the view off the middle.
    fn padding_centred(self, insets: Insets) -> PaddingCentred<impl Node<M>> {
        PaddingCentred::new(Element::lower(self), insets)
    }

    /// Inset this view on every side by `part` / `whole` of the space it is
    /// offered: a dot over the middle quarter of a cell is the cell inset by
    /// 3 / 8, at every size.
    fn padding_fraction(self, part: i32, whole: i32) -> PaddingFraction<impl Node<M>> {
        PaddingFraction::new(Element::lower(self), part, whole)
    }

    /// Paint `shape` behind this view, at its bounds: filled in an ink
    /// (`Ink::Black`), outlined (`Paint::Stroke(2, Ink::Black)`), or not at all
    /// (`Paint::None`), so a style chosen at run time is one modifier.
    fn background(self, shape: Shape, paint: impl Into<Paint>) -> Decorated<impl Node<M>> {
        Decorated::painted(Element::lower(self), shape, paint.into())
    }

    /// Outline this view's bounds in `shape`, `width` pixels wide, in ink:
    /// the shape first, as in [`background`](Modifiers::background).
    fn border(self, shape: Shape, width: i32) -> Decorated<impl Node<M>> {
        Decorated::border(Element::lower(self), shape, width)
    }

    /// Lay `view` over this one, centred and offered this one's size: a
    /// badge on an icon, a figure on a ring. This view decides the size. To
    /// put a dialog over a whole screen, use
    /// [`NavigationScreen::cover`](crate::NavigationScreen::cover).
    fn overlay<O: Element<M>>(self, view: O) -> Overlay<impl Node<M>, impl Node<M>> {
        Overlay::new(Element::lower(self), Element::lower(view))
    }

    /// Report this view for tests (the `inspect` feature) as `report` says;
    /// without the feature the view is left as it was.
    #[cfg(feature = "inspect")]
    #[inline(always)]
    fn report(self, report: Report) -> impl Element<M> {
        described::Described::new(Element::lower(self), report)
    }

    /// Report this view for tests (the `inspect` feature is off: nothing).
    #[cfg(not(feature = "inspect"))]
    #[inline(always)]
    fn report(self, report: Report) -> impl Element<M> {
        let _ = report;
        self
    }

    /// Make this view at least `width` by `height`, centred in the room it
    /// gains; it is offered what it was.
    fn frame_min(self, width: i32, height: i32) -> FrameMin<impl Node<M>> {
        FrameMin::new(
            Element::lower(self),
            crate::geometry::Size::new(width, height),
        )
    }

    /// Give this view all the room it is offered on every bounded axis,
    /// centred in it.
    fn frame_fill(self) -> FrameFill<impl Node<M>> {
        FrameFill::new(Element::lower(self))
    }

    /// Take all the width offered, at this view's own height, placed at
    /// `alignment` across it. Flexible, so in a stack it takes the room its
    /// neighbours leave: a title before a trailing badge, a label before its
    /// value.
    fn fill_width(self, alignment: Alignment) -> FrameFill<impl Node<M>> {
        FrameFill::width(Element::lower(self), alignment)
    }

    /// Report no wider than offered, even when the content is wider, placed
    /// at `alignment` across that width: a row that gives up its gap
    /// before it pushes past its parent.
    fn compressible(self, alignment: Alignment) -> Compressible<impl Node<M>> {
        Compressible::new(Element::lower(self), alignment)
    }

    /// Lay `view` behind this one, offered this one's size: a background
    /// drawn of its own, a plaque.
    fn background_view<B: Element<M>>(self, view: B) -> Overlay<impl Node<M>, impl Node<M>> {
        Overlay::new(Element::lower(self), Element::lower(view)).behind()
    }

    /// Paint `look` in this view's place while something inside it holds
    /// the key focus: a card inverted when it is the one Confirm would open.
    ///
    /// This view declares the taps and decides the size; `look` is offered
    /// that size and only painted. Both are built with the body, and the
    /// choice is made once focus is known, as the frame is painted.
    ///
    /// ```rust
    /// # use xpui::{Ink, Modifiers, Shape, Text, VStack, vstack};
    /// # #[derive(Clone, Copy)]
    /// # enum Msg { Open(usize) }
    /// # xpui::testing::install();
    /// let card = |index: usize, focused: bool| {
    ///     let ink = if focused { Ink::White } else { Ink::Black };
    ///     let paint = if focused { Ink::Black.into() } else { xpui::Paint::Stroke(1, ink) };
    ///     Text::new("Emma").foreground(ink).padding(8).background(Shape::Rect, paint)
    /// };
    /// let shelf: VStack<Msg> = vstack![8;
    ///     card(0, false).on_tap(Msg::Open(0)).when_focused(card(0, true)),
    ///     card(1, false).on_tap(Msg::Open(1)).when_focused(card(1, true)),
    /// ];
    /// ```
    fn when_focused<L: Element<M>>(self, look: L) -> Focused<impl Node<M>, impl Node<M>> {
        Focused::new(Element::lower(self), Element::lower(look))
    }

    /// Ring this view while something inside it holds the key focus.
    fn focus_ring(self) -> FocusRing<impl Node<M>> {
        FocusRing::new(Element::lower(self))
    }

    /// Mark every selection in this view, focus rings, buttons and tabs
    /// alike, in `style` rather than the app's.
    fn selection_style(self, style: SelectionStyle) -> SelectionStyled<impl Node<M>> {
        SelectionStyled::new(Element::lower(self), style)
    }

    /// Mark this view in the selection style in force while `selected`: the
    /// app's selection, shown on every board, not the key focus.
    fn selected(self, selected: bool) -> Selected<impl Node<M>> {
        Selected::new(Element::lower(self), selected)
    }

    /// Mark this view in `style` while `selected`, on every board, leaving
    /// the style in force round it as it is.
    fn selected_in(self, selected: bool, style: SelectionStyle) -> SelectedIn<impl Node<M>> {
        SelectedIn::new(Element::lower(self), selected, style)
    }

    /// Call `draw(bounds, focused)` over this view as it paints, `focused`
    /// while something inside it holds the key focus: a mark of its own.
    fn focus_mark<F: Fn(&Pen, Rect, bool)>(self, draw: F) -> FocusMark<impl Node<M>, F> {
        FocusMark::new(Element::lower(self), draw)
    }

    /// Keep this view's space but draw and declare nothing while `hidden`.
    fn hidden_if(self, hidden: bool) -> Hidden<impl Node<M>> {
        Hidden::new(Element::lower(self), hidden)
    }

    /// Lay a confirmation dialog over this view while `presented` holds: a
    /// choice sends `on_select(index)`, and Back or a tap outside it sends
    /// `on_dismiss`.
    fn confirmation_dialog<S: Into<String>>(
        self,
        presented: bool,
        title: impl Into<String>,
        choices: impl IntoIterator<Item = S>,
        on_select: fn(usize) -> M,
        on_dismiss: M,
    ) -> ConfirmationDialog<Self, M>
    where
        M: Clone,
    {
        ConfirmationDialog::new(self, presented, title, choices, on_select, on_dismiss)
    }
}

impl<M, E: Element<M>> Modifiers<M> for E {}

#[cfg(test)]
mod tests;
