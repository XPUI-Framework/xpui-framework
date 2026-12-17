//! The fake host itself: how it is installed, what it paints into the log, and
//! the input and clock it reports.

use alloc::boxed::Box;
use alloc::string::ToString;

use super::metrics::{
    READER_FONT, TITLE_FONT, UI_FONT, UI_SMALL_FONT, line_height, screen, text_width,
};
use super::ops::{DrawOp, RectKind};
use super::state::{
    CAN_GO_BACK, FINISHES, HAS_KEYS, HAS_LEFT_RIGHT_KEYS, HAS_TOUCHSCREEN, HELD, HOME_GESTURE,
    LONG, NOW, PRESENTS, PRESSED, REFRESHES, SWIPE, SWIPE_MOVES_SELECTION, UNAVAILABLE_TEXT,
    mark_read, push, tell_back_button,
};
use crate::geometry::{Point, Rect, Size};
use crate::host::{
    Clock, FontId, FontRole, FontStyle, IconRef, Ink, InputSource, Navigator, Shape, Surface,
    TextMetrics,
};
use crate::screen::Driver;
use crate::{Key, SwipeDir};

/// The fake host.
pub struct TestHost;

pub(super) static TEST_HOST: TestHost = TestHost;

/// Installs the fake as the host and the navigator, each only if none is installed yet.
///
/// Idempotent, so every test may call it. **Idempotent means it will not take the global back off another host.** A
/// test binary that installs a real backend — to render pixels — and then
/// calls this gets the backend, not the fake, and every `drawn_*` accessor
/// comes back empty while the assertions read as though the screen drew
/// nothing.
///
/// The fix is not a flag: put behaviour tests and pixel tests in *separate
/// files*. Cargo gives each integration test file its own process, which is
/// the only reliable way to keep two global hosts apart. [`install_forced`]
/// exists for the case where one process genuinely must swap back.
pub fn install() {
    if !crate::host::is_installed() {
        // Safety: tests are single-threaded per case and nothing has rendered.
        unsafe { crate::host::install(&TEST_HOST) };
    }
    if !crate::host::is_navigator_installed() {
        // Safety: as above.
        unsafe { crate::host::install_navigator(&TEST_HOST) };
    }
}

/// Installs the fake **over** whatever host is already there.
///
/// For a test binary that must alternate between the fake and a real backend
/// in one process. Prefer separate test files; this is the escape hatch, and
/// it is as unsafe as `install` for the same reason.
///
/// # Safety
/// Same contract as [`crate::host::install`]: before any frame runs, and never
/// concurrently with one.
pub unsafe fn install_forced() {
    // Safety: forwarded to the caller.
    unsafe { crate::host::install(&TEST_HOST) };
    if !crate::host::is_navigator_installed() {
        // Safety: as above.
        unsafe { crate::host::install_navigator(&TEST_HOST) };
    }
}

impl Surface for TestHost {
    fn screen_size(&self) -> Size {
        screen()
    }

    fn clear(&self) {
        push(DrawOp::Clear);
    }

    fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle) {
        if font.0 == 0 {
            // A font this build omitted draws nothing. Counted, so a test can
            // still prove the framework never asked.
            UNAVAILABLE_TEXT.with(|count| count.set(count.get() + 1));
            return;
        }
        push(DrawOp::Text {
            origin,
            text: text.to_string(),
            font: font.0,
            style,
            ink: Ink::Black,
        });
    }

    fn fill_rect(&self, rect: Rect, black: bool) {
        push(DrawOp::Rect {
            rect,
            kind: RectKind::Filled,
            black,
        });
    }

    fn stroke_rect(&self, rect: Rect) {
        push(DrawOp::Rect {
            rect,
            kind: RectKind::Stroked,
            black: true,
        });
    }

    fn draw_line(&self, from: Point, to: Point) {
        push(DrawOp::Line { from, to });
    }

    fn fill_rect_dither(&self, rect: Rect, light: bool) {
        push(DrawOp::Rect {
            rect,
            kind: RectKind::Dither,
            black: light,
        });
    }

    fn set_clip(&self, rect: Option<Rect>) {
        push(DrawOp::Clip(rect));
    }

    fn scrim(&self, rect: Rect) {
        push(DrawOp::Rect {
            rect,
            kind: RectKind::Scrim,
            black: true,
        });
    }

    fn draw_image(&self, origin: Point, data: &[u8], size: Size) {
        push(DrawOp::Image {
            origin,
            size,
            bytes: data.len(),
        });
    }

    fn draw_icon(&self, origin: Point, icon: IconRef) {
        push(DrawOp::Icon { origin, icon });
    }

    /// Reports the requested size, so icon layout is predictable.
    fn icon_size(&self, icon: IconRef) -> i32 {
        icon.size
    }

    #[cfg(feature = "inspect")]
    fn describe(&self, kind: &str, rect: Rect, label: &str, props: &[(&str, &str)]) {
        super::reports::record(kind, rect, label, props);
    }

    fn fill_shape(&self, rect: Rect, shape: Shape, ink: Ink) {
        push(DrawOp::Shape {
            rect,
            shape,
            stroke: None,
            ink,
        });
    }

    fn stroke_shape(&self, rect: Rect, shape: Shape, width: i32, ink: Ink) {
        push(DrawOp::Shape {
            rect,
            shape,
            stroke: Some(width),
            ink,
        });
    }

    fn draw_thick_line(&self, from: Point, to: Point, width: i32, ink: Ink) {
        // As wide as it is drawn: a width of 0 is a pixel on every host.
        push(DrawOp::ThickLine {
            from,
            to,
            width: width.max(1),
            ink,
        });
    }

    fn fill_triangle(&self, first: Point, second: Point, third: Point, ink: Ink) {
        push(DrawOp::Triangle {
            corners: [first, second, third],
            ink,
        });
    }

    fn draw_text_ink(&self, origin: Point, text: &str, font: FontId, style: FontStyle, ink: Ink) {
        if font.0 == 0 {
            UNAVAILABLE_TEXT.with(|count| count.set(count.get() + 1));
            return;
        }
        push(DrawOp::Text {
            origin,
            text: text.to_string(),
            font: font.0,
            style,
            ink,
        });
    }

    fn refresh(&self) {
        REFRESHES.with(|count| count.set(count.get() + 1));
    }
}

impl TextMetrics for TestHost {
    fn font(&self, role: FontRole) -> FontId {
        FontId(match role {
            FontRole::Ui => UI_FONT,
            FontRole::UiSmall => UI_SMALL_FONT,
            FontRole::Reader => READER_FONT,
            FontRole::Title => TITLE_FONT,
        })
    }

    fn text_width(&self, font: FontId, text: &str, _style: FontStyle) -> i32 {
        if font.0 == 0 {
            return 0;
        }
        text_width(text, font.0)
    }

    fn line_height(&self, font: FontId) -> i32 {
        if font.0 == 0 {
            return 0;
        }
        line_height(font.0)
    }
}

/// The fake navigator: records what a screen asked for rather than doing it,
/// so a test can assert that Back actually reached the navigation.
impl Navigator for TestHost {
    fn screen_title(&self) -> &'static str {
        "Test"
    }

    fn dismiss(&self) {
        FINISHES.with(|count| count.set(count.get() + 1));
    }

    fn can_go_back(&self) -> bool {
        CAN_GO_BACK.with(|flag| flag.get())
    }

    fn present(&self, screen: Box<dyn Driver>) -> Option<Box<dyn Driver>> {
        PRESENTS.with(|count| count.set(count.get() + 1));
        // Nothing here owns a stack, so the screen goes back to the caller —
        // the same answer a host whose navigation lives elsewhere gives.
        Some(screen)
    }
}

/// No input by default. A test that needs a touch drives the view directly.
///
/// Nothing is consumed by reading, as the trait promises: an injected edge
/// reads the same all frame, and `next_frame`, `reset` or the next write after
/// a read is what ends it.
impl InputSource for TestHost {
    fn was_pressed(&self, button: Key) -> bool {
        mark_read();
        PRESSED.with(|pressed| pressed.get() == Some(button))
    }

    fn is_pressed(&self, button: Key) -> bool {
        // A level, not an edge: it stays true until the test lets go, which is
        // what auto-repeat reads.
        HELD.with(|held| held.get() == Some(button))
    }

    fn long_pressed(&self, button: Key) -> bool {
        LONG.with(|long| long.get() == Some(true))
            && PRESSED.with(|pressed| pressed.get() == Some(button))
    }

    fn double_pressed(&self, button: Key) -> bool {
        LONG.with(|long| long.get() == Some(false))
            && PRESSED.with(|pressed| pressed.get() == Some(button))
    }

    fn was_released(&self, _button: Key) -> bool {
        false
    }

    fn has_touch(&self) -> bool {
        false
    }

    fn has_left_right_keys(&self) -> bool {
        HAS_LEFT_RIGHT_KEYS.with(|flag| flag.get())
    }

    fn has_keys(&self) -> bool {
        HAS_KEYS.with(|flag| flag.get())
    }

    fn has_touchscreen(&self) -> bool {
        HAS_TOUCHSCREEN.with(|flag| flag.get())
    }

    fn tap(&self) -> Option<Point> {
        None
    }

    fn touch_held(&self) -> Option<Point> {
        None
    }

    fn touch_released(&self) -> bool {
        false
    }

    fn swipe(&self) -> SwipeDir {
        mark_read();
        SWIPE.with(|swipe| swipe.get())
    }

    fn was_back_gesture(&self) -> bool {
        false
    }

    fn swipe_moves_selection(&self) -> bool {
        SWIPE_MOVES_SELECTION.with(|flag| flag.get())
    }

    fn back_button(&self, rect: Rect) {
        tell_back_button(rect);
    }

    fn was_home_gesture(&self) -> bool {
        HOME_GESTURE.with(|flag| flag.get())
    }
}

impl Clock for TestHost {
    fn millis(&self) -> u32 {
        NOW.with(|now| now.get())
    }
}
