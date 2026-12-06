//! A progress bar and its figure.

use alloc::string::String;

use crate::geometry::{Point, Rect, Size};
use crate::host::text_layout::draw_truncated;
use crate::host::{Font, Ink, Theme, ThemeMetric};
use crate::view::View;
use crate::widgets::readout::Readout;

/// Between the bar and its label.
const GAP: i32 = 8;

/// A progress bar with its figure after it: "62%" unless told otherwise.
///
/// The figure's room is as wide as "100%" whatever the value, so a column of
/// these lines its bars up, and a bar does not jump as its number grows. A
/// [`label`](ProgressView::label) gets the room its own text needs instead.
/// It takes the width it is offered.
///
/// ```rust
/// # use xpui::ProgressView;
/// # xpui::testing::install();
/// ProgressView::percent(62);
/// ProgressView::new(3, 12).label("3 of 12");
/// ```
pub struct ProgressView {
    current: u32,
    total: u32,
    label: Option<String>,
    measured: Size,
    /// Width of the label's room.
    room: i32,
}

impl ProgressView {
    /// `current` out of `total`, labelled with the percentage.
    pub fn new(current: u32, total: u32) -> Self {
        ProgressView {
            current,
            total,
            label: None,
            measured: Size::ZERO,
            room: 0,
        }
    }

    /// `percent` out of 100.
    pub fn percent(percent: u32) -> Self {
        Self::new(percent.min(100), 100)
    }

    /// Labels it `label` rather than with the percentage.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(super) fn percentage(&self) -> i32 {
        if self.total == 0 {
            return 0;
        }
        // 32-bit: a `u64` divide costs a kilobyte on a 32-bit target. Scaled
        // down first, so `current * 100` cannot overflow.
        let shift = (32 - self.total.leading_zeros()).saturating_sub(24);
        let total = (self.total >> shift).max(1);
        let current = (self.current.min(self.total) >> shift).min(total);
        (current * 100 / total) as i32
    }

    fn bar_height() -> i32 {
        Theme::metric(ThemeMetric::ProgressBarHeight)
    }
}

impl<M> View<M> for ProgressView {
    fn measure(&mut self, available: Size) {
        let font = Font::ui_small();
        let widest = match &self.label {
            Some(label) => font.text_width(label),
            None => font.text_width("100%"),
        };
        self.room = widest.min(available.width / 2).max(0);
        let height = Self::bar_height().max(font.line_height());
        self.measured = Size::new(available.width.max(0), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!("progress", Rect { origin, size: self.measured }, self.label.as_deref().unwrap_or(""),
            "value" => crate::host::inspect::Num::new(self.current as i32).as_str(),
            "total" => crate::host::inspect::Num::new(self.total as i32).as_str());
        let font = Font::ui_small();
        let bar = Self::bar_height();
        let width = self.measured.width - self.room - GAP;
        if width > 0 && self.total > 0 {
            let y = origin.y + (self.measured.height - bar) / 2;
            let track = Rect::new(origin.x, y, width, bar);
            Theme::draw_progress_bar(track, self.current, self.total);
        }
        let readout;
        let label = match &self.label {
            Some(label) => label.as_str(),
            None => {
                readout = Readout::new(self.percentage(), "%");
                readout.as_str()
            }
        };
        // Right-aligned in its room, so the figures line up on their ends.
        let used = font.text_width(label).min(self.room);
        let at = Point::new(
            origin.x + self.measured.width - used,
            origin.y + (self.measured.height - font.line_height()) / 2,
        );
        draw_truncated(at, label, font, self.room, Ink::Black);
    }
}
