//! A bar's style: its presets and changers, how wide the part done is, and
//! what each style draws on the fake.

use super::ProgressBarStyle;
use crate::geometry::{Point, Size};
use crate::host::{Ink, Shape};
use crate::testing;
use crate::view::Node;
use crate::{Linear, ProgressView};

const CAPSULE: ProgressBarStyle = ProgressBarStyle::filled().shape(Shape::Capsule);

/// Every op `view` draws offered 200 by 100 at (10, 20), as lines.
fn drawn(view: ProgressView<'_, Linear>) -> Vec<String> {
    testing::install();
    testing::reset();
    let mut bar = testing::lower::<()>(view.label(""));
    bar.measure(Size::new(200, 100));
    bar.render(Point::new(10, 20));
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

#[test]
fn the_theme_draws_the_default_and_xpui_draws_filled() {
    assert_eq!(ProgressBarStyle::default(), ProgressBarStyle::themed());
    assert_ne!(ProgressBarStyle::filled(), ProgressBarStyle::themed());
    // A change to the theme's bar is that change to `filled`.
    assert_eq!(
        ProgressBarStyle::themed().shape(Shape::Capsule),
        CAPSULE,
        "a changed theme's bar is drawn"
    );
    assert_eq!(
        ProgressBarStyle::themed().no_stroke(),
        ProgressBarStyle::filled()
    );
}

#[test]
fn each_changer_changes_its_part_only() {
    let filled = ProgressBarStyle::filled();
    assert_eq!(filled.track(Ink::LightGrey), filled, "the track's default");
    assert_eq!(filled.fill(Ink::Black), filled, "the fill's default");
    assert_eq!(filled.shape(Shape::Rect), filled, "the shape's default");
    assert_ne!(filled.track(Ink::White), filled);
    assert_ne!(filled.fill(Ink::Grey), filled);
    assert_ne!(CAPSULE, filled);
    let outlined = filled.stroke(1, Ink::Black);
    assert_ne!(outlined, filled);
    assert_eq!(outlined.no_stroke(), filled);
    assert_eq!(filled.stroke(0, Ink::Black), filled, "0 wide is none");
    assert_eq!(filled.stroke(-3, Ink::Black), filled, "below 0 is none");
}

#[test]
fn a_rect_fills_its_share_and_a_pixel_at_least() {
    let rect = ProgressBarStyle::filled();
    assert_eq!(rect.done(200, 10, 1, 4), 50);
    assert_eq!(rect.done(200, 10, 37, 100), 74);
    assert_eq!(rect.done(200, 10, 1, 1000), 1, "a sliver, never nothing");
}

#[test]
fn a_capsule_fills_at_least_its_height() {
    assert_eq!(CAPSULE.done(200, 10, 1, 100), 10, "a round dot");
    assert_eq!(CAPSULE.done(200, 10, 1, 1_000_000), 10);
    assert_eq!(
        CAPSULE.done(200, 10, 37, 100),
        74,
        "past the dot, its share"
    );
    assert_eq!(CAPSULE.done(6, 10, 1, 100), 6, "never past the bar");
    let rounded = ProgressBarStyle::filled().shape(Shape::Rounded(3));
    assert_eq!(rounded.done(200, 10, 1, 100), 6, "twice the radius");
}

#[test]
fn zero_fills_nothing_and_full_fills_the_bar() {
    for style in [ProgressBarStyle::filled(), CAPSULE] {
        assert_eq!(style.done(200, 10, 0, 100), 0, "{style:?}");
        assert_eq!(style.done(200, 10, 100, 100), 200, "{style:?}");
        assert_eq!(style.done(200, 10, 150, 100), 200, "past full, {style:?}");
        assert_eq!(style.done(200, 10, 5, 0), 0, "a zero total, {style:?}");
        assert_eq!(style.done(0, 10, 5, 10), 0, "no width, {style:?}");
    }
}

#[test]
fn a_large_total_never_overflows_32_bits() {
    let rect = ProgressBarStyle::filled();
    // Three quarters of 1448 is 1086; scaled down, within a pixel of it.
    let three_quarters = rect.done(1448, 10, 3_000_000_000, 4_000_000_000);
    assert!((1085..=1086).contains(&three_quarters), "{three_quarters}");
    assert_eq!(rect.done(1 << 24, 10, u32::MAX, u32::MAX), 1 << 24);
}

#[test]
fn the_default_is_the_themes_bar() {
    let lines = drawn(ProgressView::percent(37));
    assert_eq!(lines, ["progress    (10,20 200x6) 37/100"]);
}

#[test]
fn filled_draws_a_light_grey_track_and_the_part_done_black() {
    let lines = drawn(ProgressView::percent(37).bar_style(ProgressBarStyle::filled()));
    assert_eq!(
        lines,
        [
            "shape       (10,20 200x6) rect fill light-grey",
            "shape       (10,20 74x6) rect fill",
        ]
    );
}

#[test]
fn a_capsule_shows_a_small_value_as_a_dot_under_its_outline() {
    let style = CAPSULE.stroke(1, Ink::Black);
    let lines = drawn(ProgressView::percent(1).bar_style(style));
    assert_eq!(
        lines,
        [
            "shape       (10,20 200x6) capsule fill light-grey",
            "shape       (10,20 6x6) capsule fill",
            "shape       (10,20 200x6) capsule stroke=1",
        ]
    );
}

#[test]
fn a_filled_bar_at_zero_is_its_track_and_with_no_total_nothing() {
    let style = ProgressBarStyle::filled();
    let empty = drawn(ProgressView::percent(0).bar_style(style));
    assert_eq!(empty, ["shape       (10,20 200x6) rect fill light-grey"]);
    let none = drawn(ProgressView::value(3, 0).bar_style(style));
    assert!(none.is_empty(), "{none:?}");
}
