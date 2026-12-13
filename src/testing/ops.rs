//! Everything the fake host was asked to draw, in the order it was asked.
//!
//! The per-kind accessors in [`super`] answer "was a list drawn, and with how
//! many rows". They cannot answer "what did this screen look like", because
//! each kind is recorded in its own list and the interleaving is lost — a
//! header drawn after the content reads the same as one drawn before it.
//!
//! This log keeps one ordered sequence instead, which is what a snapshot
//! compares. The per-kind accessors are derived from it, so both views of the
//! same frame agree by construction.

use alloc::string::String;
use alloc::vec::Vec;

use crate::geometry::{Point, Rect, Size};
use crate::host::{ControlState, FontStyle, IconRef, Ink, Shape};

/// How a rectangle was painted.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RectKind {
    /// Solid ink or background.
    Filled,
    /// An outline, one pixel wide.
    Stroked,
    /// Dithered, which reads as grey on a 1-bit panel.
    Dither,
    /// Darkened without erasing, so what was behind stays legible.
    Scrim,
}

/// The title, subtitle and value of a list row, as the theme asked for them.
///
/// `None` is a field the row omitted, which is how a host chooses a one- or
/// two-line row.
pub type RowCells = [Option<String>; 3];

/// One call the framework made on the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawOp {
    /// The whole panel cleared to background.
    Clear,
    /// A line of text.
    Text {
        /// Its top-left corner, not a baseline.
        origin: Point,
        /// The string as drawn.
        text: String,
        /// The host's font id.
        font: i32,
        /// Weight and slant.
        style: FontStyle,
        /// What it was drawn in: black unless the caller asked otherwise.
        ink: Ink,
    },
    /// A rectangle, painted one of four ways.
    Rect {
        /// The rectangle.
        rect: Rect,
        /// How it was painted.
        kind: RectKind,
        /// Ink or background. Only meaningful for [`RectKind::Filled`]; a
        /// dither carries `light` here instead.
        black: bool,
    },
    /// A one-pixel line.
    Line {
        /// One end.
        from: Point,
        /// The other end.
        to: Point,
    },
    /// A filled or stroked shape.
    Shape {
        /// The rect the shape sits in.
        rect: Rect,
        /// Its outline.
        shape: Shape,
        /// The stroke width, or `None` for a fill.
        stroke: Option<i32>,
        /// What it was painted with.
        ink: Ink,
    },
    /// A line wider than a pixel.
    ThickLine {
        /// One end.
        from: Point,
        /// The other end.
        to: Point,
        /// Its width in pixels.
        width: i32,
        /// What it was drawn in.
        ink: Ink,
    },
    /// A filled triangle.
    Triangle {
        /// Its corners, as given.
        corners: [Point; 3],
        /// What it was painted with.
        ink: Ink,
    },
    /// A 1-bit bitmap.
    Image {
        /// Its top-left corner.
        origin: Point,
        /// Its width and height in pixels.
        size: Size,
        /// Bytes handed over, so a test can tell an empty bitmap from a real
        /// one without the log holding the pixels.
        bytes: usize,
    },
    /// An icon the host owns.
    Icon {
        /// Its top-left corner.
        origin: Point,
        /// Which icon, and at what size.
        icon: IconRef,
    },
    /// A clip set on the host, or lifted when `None`.
    Clip(Option<Rect>),
    /// The header band.
    Header {
        /// The title, or `None` for an empty band.
        title: Option<String>,
        /// A second line, when the caller gave one.
        subtitle: Option<String>,
    },
    /// A section heading.
    SubHeader {
        /// The band it occupies.
        rect: Rect,
        /// The heading.
        label: String,
        /// A right-aligned value, when the screen gave one.
        right: Option<String>,
    },
    /// The button hints in meaning order: back, confirm, previous, next.
    ///
    /// `None` is the host's own standard label for that slot, a word the host
    /// owns is recorded as `<edit>`, `<done>`, `<cancel>`, `<left>` or
    /// `<right>`, and a blank slot is an empty string.
    Hints([Option<String>; 4]),
    /// A determinate progress bar.
    ProgressBar {
        /// The band it occupies.
        rect: Rect,
        /// Progress so far, out of `total`.
        current: u32,
        /// The whole.
        total: u32,
    },
    /// A themed slider.
    Slider {
        /// The whole control.
        rect: Rect,
        /// Where the knob sits, out of `max`.
        value: i32,
        /// The top of the range.
        max: i32,
        /// Idle, focused or open.
        state: ControlState,
    },
    /// The scroll indicator beside a scrolling region.
    ScrollIndicator {
        /// The band it occupies.
        rect: Rect,
        /// How tall the content is.
        content: i32,
        /// How much of the content the window shows.
        visible: i32,
        /// How far down the window sits.
        offset: i32,
    },
    /// A themed list.
    List {
        /// The region the list occupies.
        rect: Rect,
        /// The selected row, or -1 for none.
        selected: i32,
        /// Every row's cells, in order.
        rows: Vec<RowCells>,
    },
    /// A themed option dialog.
    OptionPopup {
        /// The dialog's title.
        title: String,
        /// The highlighted option.
        selected: i32,
        /// Every option's label, in order.
        options: Vec<Option<String>>,
    },
}
