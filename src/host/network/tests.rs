//! The network sign, on the fake's 480×800 panel: a bar 40 px tall, 8 px
//! down, across 16 to 464, so the sign is 24 px square at 440.

use super::set_network_activity;
use crate::NavigationScreen;
use crate::geometry::Point;
use crate::testing;
use crate::view::Node;
use crate::widgets::Text;

/// Where the sign's square is drawn: its left edge and top.
const SIGN: (i32, i32) = (440, 8 + (40 - 24) / 2);

fn fresh() {
    testing::install();
    testing::reset();
}

/// The draw calls from the `from`th on, one line each.
fn lines_from(from: usize) -> Vec<String> {
    testing::ops_log()[from..]
        .iter()
        .map(|op| op.to_line())
        .collect()
}

/// Paints a screen whose bar says `title`, as a paint does: what was drawn
/// outside one is drawn over. Answers how many draw calls came before.
fn paint(title: &str) -> usize {
    crate::host::chrome::clear_needs_paint();
    let from = testing::ops_log().len();
    let mut screen = testing::lower::<u8>(NavigationScreen::new(Text::new("x")).title(title));
    screen.measure(testing::screen());
    screen.render(Point::ORIGIN);
    from
}

/// Where the way back, the arrow and the title, ends across on a pushed
/// screen whose bar says `title`, on a board without a touchscreen.
fn back_reaches(title: &str) -> i32 {
    testing::set_has_touchscreen(false);
    let screen = NavigationScreen::new(Text::new("x"))
        .title(title)
        .back_button(true);
    let mut screen = testing::lower::<u8>(screen);
    screen.measure(testing::screen());
    let mut out = crate::view::Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    out.items()
        .iter()
        .find(|item| matches!(item.trigger, crate::view::Trigger::Back))
        .map_or(0, |item| item.rect.right())
}

/// The ring's dots among `lines`, inside the sign's square.
fn dots(lines: &[String]) -> usize {
    let inside = |line: &&String| {
        let x = line
            .split('(')
            .nth(1)
            .and_then(|rest| rest.split(',').next());
        x.and_then(|x| x.parse::<i32>().ok())
            .is_some_and(|x| (SIGN.0..SIGN.0 + 24).contains(&x))
    };
    lines
        .iter()
        .filter(|line| line.contains("circle"))
        .filter(inside)
        .count()
}

/// While the network is in use, the bar keeps room for the sign at the end
/// of the title's and draws it there; once it is not, a paint is asked for,
/// and the next paint has neither.
#[test]
fn the_bar_draws_the_sign_while_the_network_is_in_use_and_not_after() {
    fresh();
    let long = "A title long enough to reach past the end of the bar, whatever the panel";
    let idle = lines_from(paint(long));
    assert_eq!(dots(&idle), 0, "{idle:?}");
    assert!(back_reaches(long) > SIGN.0 - 8, "the title takes the room");
    set_network_activity(true);
    let busy = lines_from(paint(long));
    assert_eq!(dots(&busy), 8, "{busy:?}");
    assert!(
        back_reaches(long) <= SIGN.0 - 8,
        "the title is cut short of it"
    );
    let updates = testing::updates();
    set_network_activity(false);
    assert_eq!(testing::updates(), updates + 1, "a paint without it");
    assert_eq!(dots(&lines_from(paint(long))), 0);
}

/// From idle, the sign is drawn at once on paper where the last bar keeps
/// room for it, and the panel refreshed: once, however many calls follow
/// before the next paint. A report draws nothing at once.
#[test]
fn from_idle_the_sign_is_drawn_and_refreshed_at_once_and_only_once() {
    fresh();
    let from = paint("Feed");
    let from = from.max(testing::ops_log().len());
    set_network_activity(true);
    assert_eq!(testing::refreshes(), 1);
    let now = lines_from(from);
    let paper = format!(
        "rect        ({},{} 24x24) filled background",
        SIGN.0, SIGN.1
    );
    assert!(
        now.first().is_some_and(|line| line.starts_with(&paper)),
        "{now:?}"
    );
    assert_eq!(dots(&now), 8, "{now:?}");
    let drawn = testing::ops_log().len();
    set_network_activity(true);
    set_network_activity(false);
    set_network_activity(true);
    assert_eq!(testing::refreshes(), 1, "still on the panel: not again");
    assert_eq!(testing::ops_log().len(), drawn);
    set_network_activity(false);
    paint("Feed");
    set_network_activity(true);
    assert_eq!(testing::refreshes(), 2, "a paint drew over it: again");
}

/// Under a popup on the panel, which says what runs already, the sign is
/// neither drawn nor refreshed: on e-paper it would cost a refresh of its
/// own. A paint takes the popup down, and the sign comes back.
#[test]
fn under_a_popup_the_sign_takes_no_refresh() {
    fresh();
    paint("Feed");
    let shown = crate::Popup::new("Loading Cover").show();
    let refreshed = testing::refreshes();
    let from = testing::ops_log().len();
    set_network_activity(true);
    assert_eq!(testing::refreshes(), refreshed);
    assert!(lines_from(from).is_empty());
    set_network_activity(false);
    drop(shown);
    paint("Feed");
    set_network_activity(true);
    assert_eq!(testing::refreshes(), refreshed + 1, "no popup: at once");
    set_network_activity(false);
}

/// With no bar painted since the last paint began, there is nowhere to put
/// the sign: nothing is drawn, and the panel is not refreshed.
#[test]
fn without_a_bar_nothing_is_drawn_at_once() {
    fresh();
    crate::host::chrome::clear_needs_paint();
    let from = testing::ops_log().len();
    set_network_activity(true);
    assert_eq!(testing::refreshes(), 0);
    assert!(lines_from(from).is_empty());
}

/// Each report moves the sign a step on, from 0; idle again, it starts over.
#[test]
fn a_report_is_a_step_and_idle_starts_over() {
    fresh();
    assert_eq!(super::activity(), None);
    set_network_activity(true);
    assert_eq!(super::activity(), Some(0));
    set_network_activity(true);
    set_network_activity(true);
    assert_eq!(super::activity(), Some(2));
    set_network_activity(false);
    assert_eq!(super::activity(), None);
    set_network_activity(true);
    assert_eq!(super::activity(), Some(0));
}
