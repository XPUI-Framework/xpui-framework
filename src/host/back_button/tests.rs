//! What the host is told of the way back, painted as an app paints a
//! screen, on the fake: a 40-px bar 8 px down, its rule at 57.
//!
//! Through the runtime and the fake's navigator, not an `App`: `App::new`
//! installs its own navigator for the whole process, and a navigation test
//! running beside these would then lose its way back.

use crate::geometry::{Point, Rect};
use crate::screen::{Driver, Runtime, Screen};
use crate::testing;
use crate::view::{Interactions, Node, Trigger, View};
use crate::{NavigationScreen, Text};

/// A screen whose bar shows the way back when `pushed`.
struct Shown {
    pushed: bool,
}

impl Screen for Shown {
    type Message = u8;

    fn body(&self) -> impl View<u8> {
        NavigationScreen::new(Text::new("x"))
            .title("Feed")
            .back_button(self.pushed)
    }

    fn update(&mut self, _: u8) {}
}

fn fresh() {
    testing::install();
    testing::reset();
}

/// Paints the screen `pushed` or not, as an app does: the screen, then
/// the frame's end.
fn paint(pushed: bool) {
    Runtime::new(Shown { pushed }).render();
    crate::screen::back_painted();
}

/// An overlay with no bar, as a dialog over the screen.
struct Over;

impl Screen for Over {
    type Message = u8;

    fn body(&self) -> impl View<u8> {
        Text::new("over")
    }

    fn update(&mut self, _: u8) {}

    fn is_overlay(&self) -> bool {
        true
    }
}

/// Where a tap is Back on the pushed screen, as XPUI routes it.
fn way_back() -> Rect {
    let screen = NavigationScreen::new(Text::new("x"))
        .title("Feed")
        .back_button(true);
    let mut screen = testing::lower::<u8>(screen);
    screen.measure(testing::screen());
    let mut out = Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    out.items()
        .iter()
        .find(|item| matches!(item.trigger, Trigger::Back))
        .map(|item| item.rect)
        .expect("a pushed screen has a way back")
}

/// A pushed screen tells the host where its way back is, the rect XPUI
/// routes a tap as Back across: from the panel's top-left corner down to
/// the rule, on a touchscreen. A root screen painted next tells it there
/// is none, with an empty rect.
#[cfg(feature = "touch")]
#[test]
fn a_pushed_screen_tells_where_its_way_back_is_and_a_root_screen_that_it_has_none() {
    fresh();
    paint(true);
    let told = testing::back_buttons();
    assert_eq!(told, [way_back()]);
    assert_eq!((told[0].x(), told[0].y(), told[0].height()), (0, 0, 57));
    assert!(told[0].width() > 40, "the arrow and the title: {told:?}");
    paint(false);
    assert_eq!(testing::back_buttons(), [way_back(), Rect::default()]);
}

/// The host is told only when the way back moved: the same screen painted
/// again tells it nothing, nor does a root screen painted first.
#[cfg(feature = "touch")]
#[test]
fn the_host_is_told_only_when_the_way_back_moved() {
    fresh();
    paint(false);
    paint(false);
    assert_eq!(testing::back_buttons(), []);
    paint(true);
    paint(true);
    assert_eq!(testing::back_buttons(), [way_back()]);
    paint(false);
    paint(false);
    assert_eq!(testing::back_buttons(), [way_back(), Rect::default()]);
}

/// A frame with an overlay over a pushed screen paints both, the pushed
/// screen first, and tells the host once, what the overlay on top leaves:
/// no way back. The frames after it tell nothing; the frame the overlay
/// has gone from tells the way back again.
#[cfg(feature = "touch")]
#[test]
fn a_frame_tells_the_host_once_however_many_screens_it_paints() {
    fresh();
    paint(true);
    let mut under = Runtime::new(Shown { pushed: true });
    let mut over = Runtime::new(Over);
    for _ in 0..2 {
        under.render();
        over.render();
        crate::screen::back_painted();
    }
    assert_eq!(testing::back_buttons(), [way_back(), Rect::default()]);
    under.render();
    crate::screen::back_painted();
    assert_eq!(
        testing::back_buttons(),
        [way_back(), Rect::default(), way_back()]
    );
}

/// In landscape the bar spans the wider panel, and the way back is told
/// where it is drawn there; on a board without a touchscreen, it is the
/// arrow and the title alone, inside the bar.
#[cfg(feature = "touch")]
#[test]
fn the_way_back_is_told_where_it_is_in_landscape_and_without_a_touchscreen() {
    fresh();
    let portrait = way_back();
    testing::set_panel(800, 480);
    paint(true);
    let landscape = testing::back_buttons();
    assert_eq!(landscape, [way_back()]);
    assert_eq!((landscape[0].x(), landscape[0].y()), (0, 0));
    assert_eq!(landscape[0].height(), portrait.height(), "down to the rule");

    fresh();
    testing::set_has_touchscreen(false);
    paint(true);
    let told = testing::back_buttons();
    assert_eq!(told, [way_back()]);
    assert_eq!((told[0].x(), told[0].y(), told[0].height()), (16, 8, 40));
}

/// Without the `touch` feature, nothing is told: no tap reaches the app.
#[cfg(not(feature = "touch"))]
#[test]
fn without_touch_nothing_is_told() {
    fresh();
    paint(true);
    paint(false);
    assert_eq!(testing::back_buttons(), []);
}
