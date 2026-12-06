//! The clock and the battery, as a line of text.

use alloc::string::String;

use crate::geometry::{Point, Size};
use crate::host::text_layout::draw_truncated;
use crate::host::{Font, Ink};
use crate::view::View;
use crate::widgets::Padded;

/// How a clock shows the hour: the reader's choice, which the app passes in.
///
/// The framework has no default: whichever the reader picked, wherever the
/// app keeps that, is the one to use.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ClockFormat {
    /// "9:41 PM": the hour from 1 to 12, then AM or PM.
    TwelveHour,
    /// "21:41": the hour from 00 to 23.
    TwentyFourHour,
}

/// A status line: "9:41 AM  87%", from whichever of the time and the charge
/// the caller has, with anything else between them.
///
/// The values come from the board; this only formats and draws them, so it
/// reads the same on every backend. Nothing known reads as nothing: it draws
/// no text, and [`text`](StatusText::text) is empty.
///
/// ```rust
/// # use xpui::{ClockFormat, StatusText};
/// # xpui::testing::install();
/// let status = StatusText::new()
///     .clock(21, 41, ClockFormat::TwelveHour)
///     .middle("Wi-Fi")
///     .battery(87);
/// assert_eq!(status.text(), "9:41 PM  Wi-Fi  87%");
/// ```
pub struct StatusText {
    clock: Option<(u8, u8, ClockFormat)>,
    middle: Option<String>,
    battery: Option<u8>,
    line: String,
    measured: Size,
}

impl Default for StatusText {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusText {
    /// A status line with nothing on it yet.
    pub fn new() -> Self {
        StatusText {
            clock: None,
            middle: None,
            battery: None,
            line: String::new(),
            measured: Size::ZERO,
        }
    }

    /// The time, `hour` from 0 to 23, shown as `format` says: the reader's
    /// choice, passed in by the app.
    pub fn clock(mut self, hour: u8, minute: u8, format: ClockFormat) -> Self {
        self.clock = Some((hour % 24, minute % 60, format));
        self.restyle()
    }

    /// `text` between the time and the charge.
    pub fn middle(mut self, text: impl Into<String>) -> Self {
        self.middle = Some(text.into());
        self.restyle()
    }

    /// The battery's charge, in percent.
    pub fn battery(mut self, percent: u8) -> Self {
        self.battery = Some(percent.min(100));
        self.restyle()
    }

    /// The line, as it is drawn.
    pub fn text(&self) -> &str {
        &self.line
    }

    /// Writes the line again from its parts, into the one string kept.
    fn restyle(mut self) -> Self {
        let mut line = core::mem::take(&mut self.line);
        line.clear();
        let mut part = |piece: &str| {
            if !line.is_empty() {
                line.push_str("  ");
            }
            line.push_str(piece);
        };
        if let Some((hour, minute, format)) = self.clock {
            let minute = Padded(u32::from(minute), 2);
            part(&match format {
                ClockFormat::TwelveHour => {
                    let twelve = match hour % 12 {
                        0 => 12,
                        hour => u32::from(hour),
                    };
                    let half = if hour < 12 { "AM" } else { "PM" };
                    crate::join!(twelve, ":", minute, " ", half)
                }
                ClockFormat::TwentyFourHour => {
                    crate::join!(Padded(u32::from(hour), 2), ":", minute)
                }
            });
        }
        if let Some(middle) = &self.middle {
            part(middle);
        }
        if let Some(battery) = self.battery {
            part(&crate::join!(battery, "%"));
        }
        self.line = line;
        self
    }
}

impl<M> View<M> for StatusText {
    fn measure(&mut self, available: Size) {
        let font = Font::ui();
        let width = font.text_width(&self.line).min(available.width.max(0));
        let height = if self.line.is_empty() {
            0
        } else {
            font.line_height()
        };
        self.measured = Size::new(width, height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!("text", crate::Rect { origin, size: self.measured }, &self.line, "role" => "status");
        draw_truncated(
            origin,
            &self.line,
            Font::ui(),
            self.measured.width,
            Ink::Black,
        );
    }
}
