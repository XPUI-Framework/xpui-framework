//! Leaf views that draw content.
//!
//! A boolean setting is [`Toggle`] — a list row whose value reads as one of
//! two words. The theme draws no switch graphic.

mod back_arrow;
mod canvas;
mod cell_grid;
mod content;
mod controls;
mod divider;
mod header_line;
mod icon_toggle;
mod image;
mod list;
mod modal;
mod pages;
mod path;
pub(crate) mod popup;
mod progress;
mod readout;
mod section;
mod segment_digits;
mod shape;
pub(crate) mod sized_canvas;
mod slider;
mod stepper;
mod text;
mod toggle;

#[cfg(test)]
mod borrowed;

pub use back_arrow::BackArrow;
pub use canvas::{Canvas, Pen};
pub use cell_grid::CellGrid;
pub(crate) use content::Ring;
pub use content::{BoxStyle, Circular, GroupBox, LabeledContent, Linear, ProgressView, StatTile};
pub use controls::{
    BackButton, Badge, BadgeState, BarButton, Button, ButtonStyle, Label, LabelStyle, TagList,
};
pub use divider::Divider;
pub use icon_toggle::IconToggle;
pub use image::{Icon, Image};
pub use list::{List, ListRow};
pub use modal::Modal;
pub use pages::{
    ClockFormat, ContentUnavailable, LoadingView, PagedView, Paging, StatusText, TabBar,
};
pub use path::Path;
pub use popup::{Popup, ShownPopup};
pub(crate) use progress::ProgressBar;
pub use progress::ProgressBarStyle;
pub use section::Section;
pub use segment_digits::SegmentDigits;
pub use shape::{Capsule, Circle, Rectangle, RoundedRectangle};
pub(crate) use sized_canvas::SizedCanvas;
pub use slider::Slider;
pub use stepper::Stepper;
pub use text::join::{__start as __join_start, Padded, Piece};
pub use text::{Text, TextAlignment};
pub use toggle::Toggle;
