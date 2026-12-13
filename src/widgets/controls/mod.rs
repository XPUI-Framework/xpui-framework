//! Controls drawn from the shared primitives: a button, a bar's icon
//! button, a label, the way back, a badge, and a list of tags.

mod back_button;
mod badge;
mod bar_button;
mod label;
mod push_button;
mod tag_list;

pub use back_button::BackButton;
pub use badge::{Badge, BadgeState};
pub use bar_button::BarButton;
pub use label::{Label, LabelStyle};
pub use push_button::{Button, ButtonStyle};
pub use tag_list::TagList;

use crate::host::{Theme, ThemeMetric};

/// The height of the bar a screen leads with, which is also how tall a
/// control in it, or any button, is.
pub(crate) fn bar_height() -> i32 {
    Theme::metric(ThemeMetric::HeaderHeight)
}

#[cfg(test)]
mod tests;
