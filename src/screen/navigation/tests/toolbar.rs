//! The toolbar: icon buttons, at most three, `?` last, never dropped, and
//! the room they leave the bar's title and detail.

use super::{fresh, shown, slash, three_icons};
use crate::host::ThemeMetric;
use crate::screen::navigation::NavigationScreen;
use crate::testing;
use crate::view::InputMask;
use crate::widgets::{BarButton, Text};

/// At 480 px a root bar with three toolbar buttons keeps every button and
/// its detail: a title too long for the room left beside the buttons is
/// cut, not a button dropped nor the detail, as the screen standards write
/// a bar (bold label, then detail).
#[test]
fn beside_three_buttons_a_long_title_is_cut_and_nothing_dropped() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x"))
        // 77 characters of 6 px: wider than the room beside the toolbar.
        .title("A title far too long to fit beside anything in the bar, on any panel at all")
        .detail("8 catalogs")
        .toolbar(three_icons());
    let (lines, out) = shown(screen);
    // Three 40-px buttons and two 9-px gaps end 16 px from the edge, so the
    // toolbar starts at 326, and the bar's room ends a gap before it.
    let toolbar = 326 - crate::screen::navigation::bar::GAP;
    let detail = testing::ops_log()
        .iter()
        .find_map(|op| match op {
            testing::DrawOp::Text { origin, text, .. } if text == "8 catalogs" => Some(origin.x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the whole detail is drawn: {lines:?}"));
    // "8 catalogs" is 60 wide, and ends at the room's end.
    assert_eq!(detail + 60, toolbar, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("text        (16,19) \"A title")),
        "the title, cut, still leads: {lines:?}"
    );
    let glyphs = lines.iter().filter(|line| line.starts_with("line")).count();
    assert_eq!(glyphs, 6, "every button drawn, 2 px wide: {lines:?}");
    let focusable = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .count();
    assert_eq!(focusable, 3, "every button a stop");
}

/// A toolbar made by a method that borrows the screen: the buttons' names
/// live as long as the body, with no `use<>` to keep them from borrowing it.
#[test]
fn a_toolbar_takes_buttons_named_from_the_screen() {
    struct Shelf {
        names: [String; 2],
        editing: bool,
    }
    impl Shelf {
        fn body(&self) -> NavigationScreen<'_, u8> {
            NavigationScreen::new(Text::new("x")).toolbar([
                BarButton::new(slash, &self.names[0], 1).shown(self.editing),
                BarButton::new(slash, &self.names[1], 2).shown(self.editing),
            ])
        }
    }
    fresh();
    let shelf = Shelf {
        names: ["Add".into(), "Remove".into()],
        editing: true,
    };
    let (_, out) = shown(shelf.body());
    let focusable = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .count();
    assert_eq!(focusable, 2, "both buttons are stops");
}

/// A button shown `false` takes no room: the one left keeps to the edge.
#[test]
fn a_hidden_button_takes_no_room() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x")).toolbar([
        BarButton::new(slash, "Add", 1).shown(false),
        BarButton::new(slash, "Remove", 2),
    ]);
    let (lines, out) = shown(screen);
    let glyphs: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("line"))
        .collect();
    assert_eq!(
        glyphs,
        [
            "line        (432,15) -> (456,39)",
            "line        (432,16) -> (456,40)"
        ],
        "{lines:?}"
    );
    let sends: Vec<_> = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .filter_map(|item| item.trigger.resolve(item.rect, 0))
        .collect();
    assert_eq!(sends, [2], "only the shown button is a stop");
}

/// `?` before another button fails the app's own tests, naming the fix.
#[test]
#[should_panic(expected = "the toolbar's `BarButton::help` goes last")]
fn help_before_another_button_fails_in_tests() {
    fresh();
    let _ = NavigationScreen::new(Text::new("x"))
        .toolbar([BarButton::help(1), BarButton::new(slash, "Add", 2)]);
}

/// Each button is reported as a button named for what it does, so a test
/// and a screen reader can find it by name rather than by its icon; the
/// icon and the `?` are how it looks, and report nothing of their own.
#[cfg(feature = "inspect")]
#[test]
fn each_button_is_reported_by_its_name() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x"))
        .toolbar([BarButton::new(slash, "Add Catalog", 1), BarButton::help(2)]);
    shown(screen);
    let buttons: Vec<_> = testing::descriptions()
        .into_iter()
        .filter(|report| report.kind == "button")
        .map(|report| (report.label.clone(), report.prop("style").map(String::from)))
        .collect();
    assert_eq!(
        buttons,
        [
            ("Add Catalog".into(), Some("icon".into())),
            ("Help".into(), Some("icon".into()))
        ]
    );
    let parts: Vec<_> = testing::descriptions()
        .into_iter()
        .filter(|report| report.kind == "image" || report.label == "?")
        .collect();
    assert!(parts.is_empty(), "{parts:?}");
}

/// `?` is a glyph like any other button's: a question mark in a ring in
/// the button's middle, with no text and no capsule.
#[test]
fn the_help_button_is_a_question_mark_in_a_ring() {
    fresh();
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).toolbar([BarButton::help(1)]));
    // The button is 424..464 across, 8..48 down; the glyph is its middle 24,
    // the ring 23 across, so it has a middle pixel.
    let at = lines
        .iter()
        .position(|line| line == "shape       (433,17 23x23) circle stroke=2")
        .unwrap_or_else(|| panic!("the ring: {lines:?}"));
    assert_eq!(
        lines[at + 2],
        "line        (440,24) -> (442,22)",
        "the hook"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("text") && line.contains("\"?\"")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("capsule")),
        "{lines:?}"
    );
}

/// The `?` drawn at the theme's `Stroke`: its ring and the `count` ops
/// after it.
fn help_at_stroke(stroke: i32, count: usize) -> Vec<String> {
    fresh();
    testing::set_metric(ThemeMetric::Stroke, stroke);
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).toolbar([BarButton::help(1)]));
    let at = lines
        .iter()
        .position(|line| line.contains("circle stroke="))
        .unwrap_or_else(|| panic!("the ring: {lines:?}"));
    lines[at..=at + count].to_vec()
}

/// A theme's `Stroke` of 2 draws the glyph's ring two pixels wide, and
/// each stroke as two hairlines side by side.
#[test]
fn a_theme_stroke_of_two_draws_two_pixel_glyphs() {
    assert_eq!(
        help_at_stroke(2, 4),
        [
            "shape       (433,17 23x23) circle stroke=2",
            "line        (440,23) -> (442,21)",
            "line        (440,24) -> (442,22)",
            "line        (442,21) -> (446,21)",
            "line        (442,22) -> (446,22)",
        ]
    );
}

/// A `Stroke` of 0, as a backend that leaves it unset answers, or of 1,
/// draws what 2 draws: a glyph is never a hairline, which breaks up on the
/// highlight's dots when slanted.
#[test]
fn a_theme_stroke_of_zero_or_one_draws_two_pixel_glyphs() {
    let two = help_at_stroke(2, 4);
    assert_eq!(two[0], "shape       (433,17 23x23) circle stroke=2");
    assert_eq!(help_at_stroke(0, 4), two);
    assert_eq!(help_at_stroke(1, 4), two);
}
