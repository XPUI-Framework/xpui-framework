//! Controls drawn from the shared primitives: a button, a label, the way
//! back, and a badge.

mod back_button;
mod badge;
mod label;
mod push_button;

pub use back_button::BackButton;
pub use badge::{Badge, BadgeState};
pub use label::{Label, LabelStyle};
pub use push_button::{ButtonStyle, PushButton};

use crate::host::{Theme, ThemeMetric};

/// The height of the bar a screen leads with, which is also how tall a
/// control in it, or any button, is.
pub(crate) fn bar_height() -> i32 {
    Theme::metric(ThemeMetric::HeaderHeight)
}

#[cfg(test)]
mod tests;
