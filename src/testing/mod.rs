//! A deterministic stand-in for a host, so layouts can be tested on a desktop
//! with no backend and no simulator.
//!
//! Enabled by `cfg(test)` here, and by the `testing` feature for crates that
//! want to test their own screens or their own backend.
//!
//! Everything drawn lands in one ordered log ([`ops_log`]). The per-kind
//! accessors below — [`drawn_text`], [`drawn_lists`] and friends — are views
//! onto that same log, so "was a list drawn" and "what did the frame look
//! like" can never disagree.
//!
//! `no_run` because the last line writes a golden file when one does not exist
//! yet, which a documentation build has no business doing:
//!
//! ```rust,no_run
//! # use xpui::{Point, Text, VStack, View, testing, vstack};
//! # use xpui::testing::Node;
//! # let mut view: VStack<()> =
//! #     vstack![8; Text::new("Wi-Fi"), Text::new("Bluetooth"), Text::new("Storage")];
//! testing::install();
//! testing::reset();
//! view.measure(testing::screen());
//! view.render(Point::ORIGIN);
//! assert_eq!(testing::drawn_text().len(), 3);
//! testing::assert_snapshot("my_screen");
//! ```

mod accessors;
#[cfg(test)]
pub(crate) mod allocations;
mod chrome;
mod host;
mod lines;
mod metrics;
mod ops;
mod recorder;
#[cfg(feature = "inspect")]
mod reports;
mod snapshot;
mod state;
#[cfg(test)]
mod tests;
#[cfg(not(target_os = "none"))]
mod ui;

pub use accessors::{
    RectDraw, TextDraw, clips, drawn_headers, drawn_hints, drawn_indicators, drawn_list_rows,
    drawn_lists, drawn_option_popups, drawn_progress_bars, drawn_rects, drawn_sliders,
    drawn_sub_headers, drawn_text,
};
pub use host::{TestHost, install, install_forced};
pub use lines::render;
pub use metrics::{
    BUTTON_HINTS_HEIGHT, CONTENT_BOTTOM, CONTENT_TOP, HEADER_HEIGHT, LIST_ROW_GAP, LIST_ROW_HEIGHT,
    LIST_ROW_HEIGHT_WITH_SUBTITLE, MIN_TOUCH_SIZE, PROGRESS_BAR_HEIGHT, SCREEN_HEIGHT,
    SCREEN_WIDTH, SIDE_PADDING, SLIDER_KNOB_HEIGHT, SLIDER_KNOB_WIDTH, SLIDER_SIDE_INSET,
    SPACING_SMALL, SUB_HEADER_HEIGHT, TOP_PADDING, VERTICAL_SPACING, line_height, screen,
    text_width,
};
pub use ops::{DrawOp, RectKind, RowCells};
pub use recorder::Recorder;

/// The engine's node, named for tests: a test may lower a view with
/// [`lower`] and measure, walk or paint it by hand. Implementing it stays
/// sealed; only XPUI's primitives are nodes.
pub use crate::view::engine::{Node, Stacking};

/// What a node declares as it is walked, named for tests that walk one by
/// hand: the table, its entries, and what each fires. Outside a test they
/// are the engine's, named at the crate root only with the `engine` feature.
pub use crate::view::interaction::{Interaction, Interactions};
pub use crate::view::trigger::{Adjust, Trigger, value_at};

/// The node `view` lowers to: what the runtime would measure, walk and
/// paint.
pub fn lower<M>(view: impl crate::View<M>) -> impl Node<M> {
    view.lower(crate::view::engine::Seal)
}
#[cfg(feature = "inspect")]
pub use reports::{Described, descriptions};
pub use snapshot::assert_snapshot;
#[cfg(test)]
pub(crate) use state::back_buttons;
#[cfg(test)]
pub(crate) use state::set_panel;
#[cfg(test)]
pub(crate) use state::unavailable_text_draws;
pub use state::{
    dismissals, hold, next_frame, ops_log, presents, press, refreshes, release, reset,
    set_can_go_back, set_has_keys, set_has_left_right_keys, set_has_touchscreen, set_home_gesture,
    set_metric, set_millis, set_swipe, set_swipe_moves_selection, updates,
};
#[cfg(test)]
pub(crate) use state::{press_double, press_long};
#[cfg(not(target_os = "none"))]
pub use ui::{Drive, Ui};
