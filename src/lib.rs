//! A declarative UI framework for e-ink screens.
//!
//! Screens are described as a tree of [`View`]s and painted through whatever
//! host the application installs. The API is deliberately SwiftUI-shaped:
//!
//! ```rust
//! # use xpui::{NavigationScreen, Spacer, Text, vstack};
//! # xpui::testing::install();
//! # let version = "1.4.2";
//! # let _: NavigationScreen<()> =
//! NavigationScreen::new(vstack![20;
//!     Text::new("Firmware"),
//!     Text::new(version).bold(),
//!     Spacer::new(),
//! ])
//! # ;
//! ```
//!
//! See [the tutorial](https://github.com/XPUI-Framework/xpui-framework/blob/main/docs/tutorial.md)
//! for a walkthrough, and
//! [the architecture](https://github.com/XPUI-Framework/xpui-framework/blob/main/docs/architecture.md)
//! for how a frame runs.
//!
//! # Layers
//!
//! - [`host`] — the traits a backend implements, and the façades widgets call.
//! - [`geometry`] — [`Point`], [`Size`], [`Rect`], [`Insets`].
//! - [`view`] — the [`View`] trait and the interaction model.
//! - [`layout`] — containers that position children: stacks, spacer, modifiers.
//! - [`widgets`] — leaves that draw: text, lists, sliders, icons.
//! - [`screen`] — the [`Screen`] contract, its runtime, and the root views.
//!
//! `unsafe` is confined to four places and stays there: the installed-host
//! globals in [`host`], the single-threaded cells of [`app`]'s shell, the
//! back arrow and the network sign a [`NavigationScreen`]'s bar draws through
//! (`static mut ARROW` and `SIGN`, linked only by an app that can push a
//! screen or uses the network), and the `testing` module —
//! its doubles, and the counting allocator one of its own tests installs.
//!
//! # Portability
//!
//! Builds `no_std` for bare-metal targets (using `alloc` against whatever heap
//! the application provides) and against `std` on a desktop so the simulator
//! and `cargo test` work unchanged. Nothing in this crate may reference a
//! product, a device or a drawing library — those belong in a backend, and
//! screens belong in the application.

#![cfg_attr(target_os = "none", no_std)]
#![deny(missing_docs)]

extern crate alloc;

pub mod app;
pub mod geometry;
pub mod host;
pub mod layout;
pub mod modified;
pub mod screen;
pub mod view;
pub mod widgets;

/// What a component or a screen is written with, in one import:
/// `use xpui::prelude::*;`.
pub mod prelude {
    pub use crate::{
        AnyView, Button, Either, ForEach, Frame, HStack, INFINITY, Ink, Insets, Modifiers, NATURAL,
        Paint, Screen, Shape, Spacer, Text, VStack, View, ZStack, frame, hstack, vstack, zstack,
    };
}

#[cfg(any(test, all(feature = "testing", not(target_os = "none"))))]
pub mod testing;

// The doubles need `std`, so on a device the feature is a mistake: one error
// that names the fix, in place of fifty that do not.
#[cfg(all(feature = "testing", target_os = "none"))]
compile_error!(
    "xpui's `testing` feature is for tests on the host: enable it under \
     [dev-dependencies], never [dependencies]"
);

/// The guides, compiled: every ```rust block in these files is a doctest, so
/// a snippet that stops matching the API fails `cargo test`. `cfg(doctest)`
/// keeps the markdown out of a real build.
#[cfg(doctest)]
mod guides {
    #[doc = include_str!("../docs/reference.md")]
    pub mod reference {}
    #[doc = include_str!("../docs/reference/lists.md")]
    pub mod reference_lists {}
    #[doc = include_str!("../docs/reference/navigation.md")]
    pub mod reference_navigation {}
    #[doc = include_str!("../docs/reference/screens.md")]
    pub mod reference_screens {}
    #[doc = include_str!("../docs/reference/views.md")]
    pub mod reference_views {}
    #[doc = include_str!("../docs/reference/layout.md")]
    pub mod reference_layout {}
    #[doc = include_str!("../docs/reference/stacks.md")]
    pub mod reference_stacks {}
    #[doc = include_str!("../docs/reference/modifiers.md")]
    pub mod reference_modifiers {}
    #[doc = include_str!("../docs/reference/text.md")]
    pub mod reference_text {}
    #[doc = include_str!("../docs/reference/images.md")]
    pub mod reference_images {}
    #[doc = include_str!("../docs/reference/controls.md")]
    pub mod reference_controls {}
    #[doc = include_str!("../docs/reference/steppers.md")]
    pub mod reference_steppers {}
    #[doc = include_str!("../docs/reference/dialogs.md")]
    pub mod reference_dialogs {}
    #[doc = include_str!("../docs/reference/indicators.md")]
    pub mod reference_indicators {}
    #[doc = include_str!("../docs/reference/boards.md")]
    pub mod reference_boards {}
    #[doc = include_str!("../docs/reference/input.md")]
    pub mod reference_input {}
    #[doc = include_str!("../docs/reference/key-rows.md")]
    pub mod reference_key_rows {}
    #[doc = include_str!("../docs/reference/theme.md")]
    pub mod reference_theme {}
    #[doc = include_str!("../docs/reference/renderer.md")]
    pub mod reference_renderer {}
    #[doc = include_str!("../docs/reference/geometry.md")]
    pub mod reference_geometry {}
    #[doc = include_str!("../docs/reference/backend-contract.md")]
    pub mod reference_backend_contract {}
    #[doc = include_str!("../docs/reference/testing.md")]
    pub mod reference_testing {}
    #[doc = include_str!("../docs/reference/driving.md")]
    pub mod reference_driving {}
    #[doc = include_str!("../docs/reference/toggles.md")]
    pub mod reference_toggles {}
    #[doc = include_str!("../docs/reference/app.md")]
    pub mod reference_app {}
    #[doc = include_str!("../docs/reference/interactions.md")]
    pub mod reference_interactions {}
    #[doc = include_str!("../docs/reference/triggers.md")]
    pub mod reference_triggers {}
    #[doc = include_str!("../docs/reference/grids.md")]
    pub mod reference_grids {}
    #[doc = include_str!("../docs/reference/shapes.md")]
    pub mod reference_shapes {}
    #[doc = include_str!("../docs/reference/buttons.md")]
    pub mod reference_buttons {}
    #[doc = include_str!("../docs/reference/values.md")]
    pub mod reference_values {}
    #[doc = include_str!("../docs/reference/pages.md")]
    pub mod reference_pages {}
    #[doc = include_str!("../docs/reference/canvas-and-chrome.md")]
    pub mod reference_canvas_and_chrome {}
    #[doc = include_str!("../docs/reference/recording.md")]
    pub mod reference_recording {}
    #[doc = include_str!("../docs/architecture.md")]
    pub mod architecture {}
    #[doc = include_str!("../docs/design.md")]
    pub mod design {}
    #[doc = include_str!("../docs/host.md")]
    pub mod host {}
    #[doc = include_str!("../docs/writing-a-backend.md")]
    pub mod writing_a_backend {}
    #[doc = include_str!("../docs/writing-a-component.md")]
    pub mod writing_a_component {}
    #[doc = include_str!("../docs/writing-a-widget.md")]
    pub mod writing_a_widget {}
    #[doc = include_str!("../skills/xpui-components/SKILL.md")]
    pub mod skill_xpui_components {}
    #[doc = include_str!("../skills/xpui-components/waiting-and-lists.md")]
    pub mod skill_xpui_components_waiting {}
    #[doc = include_str!("../docs/testing.md")]
    pub mod testing_guide {}
    #[doc = include_str!("../README.md")]
    pub mod readme {}
    #[doc = include_str!("../docs/tutorial.md")]
    pub mod tutorial {}
    #[doc = include_str!("../docs/a-second-screen.md")]
    pub mod a_second_screen {}
}

pub use app::App;
pub use geometry::{Edges, Insets, Point, Rect, Size};
pub use host::{
    ControlState, Font, FontId, FontRole, FontStyle, Hint, HintWord, IconRef, Ink, Input, Key,
    KeyRow, Navigator, Renderer, RowKey, ScreenChrome, Shape, SwipeDir, Theme, ThemeMetric,
    dismiss, millis, present, request_update,
};
#[doc(hidden)]
pub use layout::Rest;
pub use layout::grid;
pub use layout::{
    Alignment, Alignment2D, CONTROL_SPACING, Columns, Description, ForEach, Frame, Grid, GridCell,
    HStack, INFINITY, LazyVStack, Modifiers, NATURAL, Paint, ScrollView, SelectionStyle, Spacer,
    VStack, ViewThatFits, ZStack,
};
pub use screen::{HintMode, NavigationScreen, OverlayPanel, Screen};
#[cfg(feature = "engine")]
pub use view::{Adjust, Interaction, Interactions, Trigger, value_at};
pub use view::{AnyView, Either, InputMask, Reading, Scrim, View};
#[cfg(feature = "engine")]
pub use view::{Node, Seal, Stacking};
#[doc(hidden)]
pub use widgets::__join_start;
pub use widgets::{
    BackArrow, Canvas, CellGrid, Divider, Icon, IconToggle, Image, List, ListRow, Modal, Pen,
    Popup, Section, ShownPopup, Slider, Stepper, Text, TextAlignment, Toggle,
};
pub use widgets::{
    BackButton, Badge, BadgeState, BarButton, Button, ButtonStyle, Label, LabelStyle, TagList,
};
pub use widgets::{
    BoxStyle, Circular, GroupBox, LabeledContent, Linear, ProgressBarStyle, ProgressView,
    SegmentDigits, StatTile,
};
pub use widgets::{Capsule, Circle, Padded, Path, Piece, Rectangle, RoundedRectangle};
pub use widgets::{
    ClockFormat, ContentUnavailable, LoadingView, PagedView, Paging, StatusText, TabBar,
};
