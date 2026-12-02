//! Wrappers that add behaviour to any view.
//!
//! All are reached through the [`Modifiers`] extension trait rather than
//! constructed directly, so a tree reads as a chain:
//!
//! ```rust
//! # use xpui::{Modifiers, Slider, Text};
//! # #[derive(Clone, Copy)]
//! # enum Msg { Decrement }
//! # xpui::testing::install();
//! # let (row, value) = (44, 40);
//! // `Text` and `Slider` are views for more than one message type, so a chain
//! // starting at one has to say which is meant. Inside a tree it never comes
//! // up: the stack knows its own and passes it down.
//! Modifiers::<Msg>::frame(Text::new("-"), row, row).on_tap(Msg::Decrement);
//! Slider::<Msg>::new(value, 100).flexible();
//! ```

mod decorated;
mod dialog;
mod flexible;
mod focus_ring;
mod frame;
mod hidden;
mod max_width;
mod overlay;
mod tappable;

pub use decorated::Decorated;
pub use dialog::ConfirmationDialog;
pub use flexible::Flexible;
pub use focus_ring::CONTROL_SPACING;
pub use focus_ring::FocusRing;
pub(crate) use focus_ring::{RING_REACH, draw_ring};
pub use frame::Frame;
pub use hidden::Hidden;
pub use max_width::MaxWidth;
pub use overlay::Overlay;
pub use tappable::Tappable;
pub(crate) use tappable::touch_area;

use alloc::string::String;

use super::{Alignment2D, Padding};
use crate::geometry::Insets;
use crate::host::{Ink, Shape};
use crate::view::{InputMask, View};

/// Chainable modifiers, available on every view.
pub trait Modifiers<M>: View<M> + Sized {
    /// Report a touch on this view, or Confirm while it holds focus, as
    /// `message`.
    ///
    /// Up and Down reach it, so a finger and a button produce the same message.
    fn on_tap(self, message: M) -> Tappable<Self, M> {
        Tappable::new(self, message)
    }

    /// Report a touch as `message`, **without** joining the focus order.
    ///
    /// For controls that are meant for a finger and would otherwise add a stop
    /// that buttons have no way to activate.
    fn on_touch(self, message: M) -> Tappable<Self, M> {
        Tappable::new(self, message).accepting(InputMask::TAP)
    }

    /// Report a press held past the long-press threshold as `message`, in
    /// addition to an ordinary tap.
    fn on_long_press(self, message: M) -> Tappable<Self, M> {
        Tappable::new(self, message).accepting(InputMask::DEFAULT.union(InputMask::LONG_PRESS))
    }

    /// Absorb the space fixed-size siblings leave along the stacking axis.
    fn flexible(self) -> Flexible<Self> {
        Flexible::new(self)
    }

    /// Fix this view's size, centring it in the frame; an axis of zero or less
    /// stays natural.
    fn frame(self, width: i32, height: i32) -> Frame<Self> {
        Frame::new(self).width(width).height(height)
    }

    /// Fix this view's size, placing it in the frame by `alignment`; an axis
    /// of zero or less stays natural.
    fn frame_aligned(self, width: i32, height: i32, alignment: Alignment2D) -> Frame<Self> {
        Frame::new(self)
            .width(width)
            .height(height)
            .align(alignment)
    }

    /// Offer this view at most `width` pixels across.
    fn max_width(self, width: i32) -> MaxWidth<Self> {
        MaxWidth::new(self, width)
    }

    /// Inset this view by `inset` pixels on every side.
    fn padding(self, inset: i32) -> Padding<M>
    where
        Self: 'static,
        M: 'static,
    {
        Padding::all(self, inset)
    }

    /// Inset this view by `insets`, one per side.
    fn padding_edges(self, insets: Insets) -> Padding<M>
    where
        Self: 'static,
        M: 'static,
    {
        Padding::new(self, insets)
    }

    /// Fill `shape` in `ink` behind this view, at its bounds.
    fn background(self, shape: Shape, ink: Ink) -> Decorated<Self> {
        Decorated::background(self, shape, ink)
    }

    /// Outline this view's bounds in `shape`, `width` pixels wide, in ink:
    /// the shape first, as in [`background`](Modifiers::background).
    fn border(self, shape: Shape, width: i32) -> Decorated<Self> {
        Decorated::border(self, shape, width)
    }

    /// Lay `view` over this one, centred and offered this one's size: a
    /// badge on an icon, a figure on a ring. This view decides the size. To
    /// put a dialog over a whole screen, use
    /// [`NavigationScreen::cover`](crate::NavigationScreen::cover).
    fn overlay<O: View<M>>(self, view: O) -> Overlay<Self, O> {
        Overlay::new(self, view)
    }

    /// Ring this view while something inside it holds the key focus.
    fn focus_ring(self) -> FocusRing<Self> {
        FocusRing::new(self)
    }

    /// Keep this view's space but draw and declare nothing while `hidden`.
    fn hidden_if(self, hidden: bool) -> Hidden<Self> {
        Hidden::new(self, hidden)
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

impl<M, V: View<M> + Sized> Modifiers<M> for V {}

#[cfg(test)]
mod tests;
