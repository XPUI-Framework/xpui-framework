//! The keys scrolling a screen that has nothing to focus: half a view per
//! press, and nothing at all when the content fits.
//!
//! The runtime reaches this through the pointers a `ScrollView` stores
//! (`Scrolls`), so these drive the real `Runtime` rather than the arithmetic.

use xpui::screen::{Driver, Runtime};
use xpui::testing::{self, SCREEN_HEIGHT};
use xpui::{Button, Element, Modifiers, ScrollView, Text, VStack};

/// A page of plain lines, none of them focusable.
struct Page {
    lines: usize,
}

impl xpui::Screen for Page {
    type Message = ();

    fn body(&self) -> impl Element<()> {
        let mut lines = VStack::<()>::new(0);
        for line in 0..self.lines {
            let text = Text::new(format!("line {line}"));
            lines = lines.push(Modifiers::<()>::frame(text, 0, 40));
        }
        ScrollView::new(lines)
    }

    fn update(&mut self, _message: ()) {}
}

fn page(lines: usize) -> Runtime<Page> {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Page { lines });
    runtime.render();
    runtime
}

/// Where the last frame drew the first line.
fn first_line_y() -> i32 {
    testing::drawn_text()
        .into_iter()
        .rev()
        .find(|(_, _, text, _, _)| text == "line 0")
        .map(|(_, y, _, _, _)| y)
        .expect("the first line is drawn")
}

/// One frame with `button` pressed, and the frame painted after it.
fn press(runtime: &mut Runtime<Page>, button: Button) {
    testing::press(button);
    runtime.loop_();
    runtime.render();
}

#[test]
fn keys_scroll_a_page_with_nothing_to_focus_by_half_its_height() {
    let mut runtime = page(60);
    let top = first_line_y();
    let half = SCREEN_HEIGHT / 2;

    press(&mut runtime, Button::Down);
    assert_eq!(
        first_line_y(),
        top - half,
        "Down: half a view, not a whole one"
    );
    press(&mut runtime, Button::PageForward);
    assert_eq!(first_line_y(), top - 2 * half, "PageForward: the same");
    press(&mut runtime, Button::Up);
    assert_eq!(first_line_y(), top - half, "Up: back half a view");
    press(&mut runtime, Button::Left);
    assert_eq!(
        first_line_y(),
        top,
        "Left, with nothing to nudge: back again"
    );
}

#[test]
fn keys_stop_at_the_end_of_the_page() {
    // 60 lines of 40: 2,400 high, so 1,600 to scroll, four half views.
    let mut runtime = page(60);
    let top = first_line_y();
    for _ in 0..6 {
        press(&mut runtime, Button::Down);
    }
    let furthest = 60 * 40 - SCREEN_HEIGHT;
    assert_eq!(first_line_y(), top - furthest, "held at the bottom");
    let updates = testing::updates();
    press(&mut runtime, Button::Down);
    assert_eq!(
        testing::updates(),
        updates,
        "and a press past it repaints nothing"
    );
}

#[test]
fn keys_leave_a_page_that_fits_where_it_is() {
    let mut runtime = page(3);
    let top = first_line_y();
    let updates = testing::updates();
    press(&mut runtime, Button::Down);
    press(&mut runtime, Button::PageForward);
    assert_eq!(first_line_y(), top);
    assert_eq!(
        testing::updates(),
        updates,
        "nothing to scroll, nothing repainted"
    );
}
