//! The façades a primitive reaches the theme and the screen's chrome
//! through: [`Theme`] and [`ScreenChrome`]. Their drawing is XPUI's own unless
//! the `engine` feature is on; what they answer is anyone's.

#[cfg(xpui_static_host)]
use super::Chrome;
use super::{ControlState, Hint, RowField, ThemeMetric};
use crate::geometry::Rect;

/// The active theme, as widgets reach for it.
///
/// What it answers is anyone's; its drawing is XPUI's own unless the `engine`
/// feature is on, so an application cannot paint themed furniture by hand:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0624")]
#[cfg_attr(feature = "engine", doc = "```ignore")]
/// # xpui::testing::install();
/// xpui::Theme::draw_sub_header(xpui::Rect::new(37, 211, 200, 30), "hand-laid", None);
/// ```
pub struct Theme;

impl Theme {
    /// See [`Chrome::metric`](super::Chrome::metric).
    pub fn metric(metric: ThemeMetric) -> i32 {
        super::current().metric(metric)
    }

    /// The region between the header and the button hints, already inset
    /// horizontally by the theme's side padding.
    pub fn content_area() -> Rect {
        let top = Self::metric(ThemeMetric::ContentTop);
        let bottom = Self::metric(ThemeMetric::ContentBottom);
        let side = Self::metric(ThemeMetric::ContentSidePadding);
        let width = super::Renderer::screen_size().width;

        Rect::new(side, top, width - side * 2, bottom - top)
    }

    drawing! {
        /// See [`Chrome::draw_sub_header`](super::Chrome::draw_sub_header).
        fn draw_sub_header(rect: Rect, label: &str, right_label: Option<&str>) {
            super::current().draw_sub_header(rect, label, right_label)
        }
    }

    drawing! {
        /// See [`Chrome::draw_progress_bar`](super::Chrome::draw_progress_bar).
        fn draw_progress_bar(rect: Rect, current: u32, total: u32) {
            super::current().draw_progress_bar(rect, current, total)
        }
    }

    drawing! {
        /// See [`Chrome::draw_slider`](super::Chrome::draw_slider).
        fn draw_slider(rect: Rect, value: i32, max: i32, state: ControlState) {
            super::current().draw_slider(rect, value, max, state)
        }
    }

    drawing! {
        /// See [`Chrome::draw_scroll_indicator`](super::Chrome::draw_scroll_indicator).
        fn draw_scroll_indicator(rect: Rect, content: i32, visible: i32, offset: i32) {
            super::current().draw_scroll_indicator(rect, content, visible, offset)
        }
    }

    drawing! {
        /// The themed list — see [`Chrome::draw_list`](super::Chrome::draw_list).
        fn draw_list<'a>(
            rect: Rect,
            rows: usize,
            selected: i32,
            row: &dyn Fn(usize, RowField) -> Option<&'a str>,
        ) {
            super::current().draw_list(rect, rows, selected, row)
        }
    }

    drawing! {
        /// See [`Chrome::draw_option_popup`](super::Chrome::draw_option_popup).
        fn draw_option_popup<'a>(
            title: &str,
            options: &dyn Fn(usize) -> Option<&'a str>,
            count: usize,
            selected: i32,
        ) {
            super::current().draw_option_popup(title, options, count, selected)
        }
    }

    /// See [`Chrome::option_popup_row_rect`](super::Chrome::option_popup_row_rect).
    pub fn option_popup_row_rect<'a>(
        title: &str,
        options: &dyn Fn(usize) -> Option<&'a str>,
        count: usize,
        index: usize,
    ) -> Option<Rect> {
        super::current().option_popup_row_rect(title, options, count, index)
    }
}

/// The screen's own furniture: header band and button hints.
///
/// Its drawing is XPUI's own unless the `engine` feature is on, so an
/// application cannot draw a header of its own:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0624")]
#[cfg_attr(feature = "engine", doc = "```ignore")]
/// # xpui::testing::install();
/// xpui::ScreenChrome::draw_header("any text");
/// ```
pub struct ScreenChrome;

impl ScreenChrome {
    drawing! {
        /// Draws the header with an explicit title.
        fn draw_header(title: &str) {
            super::current().draw_header(Some(title), None)
        }
    }

    drawing! {
        /// Draws the header with the screen's own translated title, fetched here
        /// rather than passed as `None`: to a `Chrome` implementation `None`
        /// means no title, and the band comes out empty.
        fn draw_screen_header() {
            super::current().draw_header(Some(Self::screen_title()), None)
        }
    }

    drawing! {
        /// See [`Chrome::draw_button_hints`](super::Chrome::draw_button_hints).
        fn draw_button_hints(back: &Hint, confirm: &Hint, previous: &Hint, next: &Hint) {
            super::current().draw_button_hints(back, confirm, previous, next)
        }
    }

    /// The running screen's own title, from the installed
    /// [`Navigator`](super::Navigator).
    pub fn screen_title() -> &'static str {
        super::navigator().screen_title()
    }
}
