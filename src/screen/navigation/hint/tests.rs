//! The line under the content: its face, and whether it shows, per screen.

use crate::NATURAL;
use crate::geometry::{Point, Rect};
use crate::host::{Font, stray};
use crate::screen::navigation::tests::{placed, probe};
use crate::screen::navigation::{HintMode, NavigationScreen};
use crate::testing;
use crate::view::{Interactions, Node};
use crate::widgets::Text;

fn fresh() {
    testing::install();
    testing::reset();
}

/// Lays `screen` out and paints it, after a tap on nothing when `stray`:
/// the draw log, and where its content went.
fn shown(screen: NavigationScreen<u8>, stray: bool) -> (Vec<String>, Rect) {
    let mut screen = testing::lower(screen);
    screen.measure(testing::screen());
    if stray {
        stray::watch();
        stray::note();
    }
    let mut out = Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    screen.render(Point::ORIGIN);
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (lines, placed())
}

fn hinted(mode: HintMode) -> NavigationScreen<'static, u8> {
    NavigationScreen::new(probe(Text::new("x")))
        .hint("Tap a cell")
        .hint_mode(mode)
}

fn hint_line(lines: &[String]) -> Option<&String> {
    lines.iter().find(|line| line.contains("\"Tap a cell\""))
}

#[test]
fn a_hint_can_be_set_in_a_bigger_face() {
    fresh();
    let small = crate::join!(" font=", Font::ui_small().id().0, " ");
    let body = crate::join!(" font=", Font::ui().id().0, " ");
    let (lines, _) = shown(
        NavigationScreen::new(probe(Text::new("x"))).hint("Tap a cell"),
        false,
    );
    assert!(
        hint_line(&lines).unwrap().contains(small.as_str()),
        "{lines:?}"
    );

    fresh();
    let screen = NavigationScreen::new(probe(Text::new("x")))
        .hint_font(Font::ui())
        .hint("Tap a cell");
    let (lines, content) = shown(screen, false);
    assert!(
        hint_line(&lines).unwrap().contains(body.as_str()),
        "{lines:?}"
    );
    // The content gives the bigger line its room.
    fresh();
    let (_, beside_small) = shown(hinted(HintMode::Always), false);
    let grown = Font::ui().line_height() - Font::ui_small().line_height();
    assert_eq!(content.height(), beside_small.height() - grown);
}

#[test]
fn a_hidden_hint_draws_nothing_and_keeps_no_line() {
    fresh();
    let (_, bare) = shown(NavigationScreen::new(probe(Text::new("x"))), false);
    fresh();
    let (lines, content) = shown(hinted(HintMode::Hidden), false);
    assert!(hint_line(&lines).is_none(), "{lines:?}");
    assert_eq!(content, bare, "the content takes the whole area");
    assert!(!stray::watched());
}

#[cfg(feature = "touch")]
#[test]
fn a_hint_after_a_stray_tap_keeps_its_line_and_shows_only_then() {
    fresh();
    let (_, always) = shown(hinted(HintMode::Always), false);
    fresh();
    let (lines, content) = shown(hinted(HintMode::AfterStrayTap), false);
    assert!(hint_line(&lines).is_none(), "not before a tap: {lines:?}");
    assert_eq!(
        content, always,
        "its line is kept: nothing moves when it shows"
    );
    assert!(stray::watched(), "the runtime is asked to notice");

    fresh();
    let (lines, _) = shown(hinted(HintMode::AfterStrayTap), true);
    assert!(
        hint_line(&lines).is_some(),
        "after a tap on nothing: {lines:?}"
    );

    // A screen with a standing hint asks for nothing: a stray tap there
    // repaints nothing.
    fresh();
    shown(hinted(HintMode::Always), false);
    assert!(!stray::watched());
}

/// The hint, its face and its mode can come in any order, again and again:
/// the last word on each counts.
#[cfg(feature = "touch")]
#[test]
fn a_hint_reads_the_same_whatever_the_order() {
    let draw = |screen: NavigationScreen<u8>| {
        fresh();
        let (lines, content) = shown(screen, false);
        (hint_line(&lines).cloned(), content)
    };
    let base = || NavigationScreen::new(probe(Text::new("x")));
    let after_tap = HintMode::AfterStrayTap;

    let font_first = draw(base().hint_font(Font::ui()).hint("Tap a cell"));
    let font_last = draw(base().hint("Tap a cell").hint_font(Font::ui()));
    assert_eq!(font_first, font_last);

    let hidden_first = draw(base().hint_mode(HintMode::Hidden).hint("Tap a cell"));
    assert_eq!(hidden_first, draw(hinted(HintMode::Hidden)));
    assert!(hidden_first.0.is_none());

    let waiting = draw(base().hint_mode(after_tap).hint("Tap a cell"));
    assert_eq!(waiting, draw(hinted(after_tap)));
    assert!(waiting.0.is_none());

    // Switched back, and asked twice: the last call counts, once.
    let back = draw(hinted(after_tap).hint_mode(HintMode::Always));
    assert_eq!(back, draw(hinted(HintMode::Always)));
    assert!(back.0.is_some());
    let twice = draw(hinted(after_tap).hint_mode(after_tap));
    assert_eq!(twice, waiting);
}

/// A footer is the screen's own line, not a hint: always shown.
#[test]
fn a_footer_shows_whatever_the_hint_mode() {
    fresh();
    let screen = NavigationScreen::new(probe(Text::new("x")))
        .footer(Text::new("Tap a cell"))
        .hint("Not this")
        .hint_mode(HintMode::Hidden);
    let (lines, _) = shown(screen, false);
    assert!(hint_line(&lines).is_some(), "{lines:?}");
    assert!(!lines.iter().any(|line| line.contains("Not this")));
}

/// No tap comes on a device without a touchscreen: the hint stays up.
#[test]
fn a_hint_after_a_stray_tap_shows_always_without_a_touchscreen() {
    fresh();
    testing::set_has_touchscreen(false);
    let (lines, _) = shown(hinted(HintMode::AfterStrayTap), false);
    assert!(hint_line(&lines).is_some(), "{lines:?}");
    assert!(!stray::watched());
}

#[cfg(feature = "inspect")]
#[cfg(feature = "touch")]
#[test]
fn a_hint_waiting_for_a_stray_tap_reports_whether_it_shows() {
    let hint = |stray: bool| {
        fresh();
        shown(hinted(HintMode::AfterStrayTap), stray);
        let hint = testing::descriptions()
            .into_iter()
            .find(|report| report.kind == "hint")
            .unwrap();
        (
            hint.prop("mode").unwrap().to_string(),
            hint.prop("shown").unwrap().to_string(),
        )
    };
    let pair = |shown: &str| (String::from("after-stray-tap"), String::from(shown));
    assert_eq!(hint(false), pair("no"));
    assert_eq!(hint(true), pair("yes"));

    // A standing hint is a text like any other, as it always was.
    fresh();
    shown(hinted(HintMode::Always), false);
    assert!(
        !testing::descriptions()
            .iter()
            .any(|report| report.kind == "hint")
    );
}

/// A button footer that comes and goes over a hint leaves the content where
/// it was when the screen keeps a button's room, and the hint stays put.
#[test]
fn a_line_with_button_room_keeps_the_content_whatever_it_holds() {
    fresh();
    let hint = |room: bool| {
        let screen = NavigationScreen::new(probe(Text::new("x"))).hint("Tap a cell");
        if room {
            screen.keep_button_room()
        } else {
            screen
        }
    };
    let button = |room: bool| {
        let next = crate::widgets::Button::new("Next", 1);
        let screen = hint(false).footer(next);
        if room {
            screen.keep_button_room()
        } else {
            screen
        }
    };
    let (plain, plain_content) = shown(hint(false), false);
    fresh();
    let (roomy, roomy_content) = shown(hint(true), false);
    fresh();
    let (with_button, button_content) = shown(button(true), false);
    let (_, bare_button_content) = shown(button(false), false);
    assert_eq!(roomy_content, button_content, "the button moves nothing");
    assert_eq!(button_content, bare_button_content, "a button is that tall");
    assert!(roomy_content.height() < plain_content.height());
    assert_eq!(hint_line(&roomy), hint_line(&plain), "the hint stays put");
    assert_eq!(
        hint_line(&with_button),
        hint_line(&plain),
        "under the button too"
    );
}

/// The top of the line that draws `text`, from the draw log.
fn top(lines: &[String], text: &str) -> i32 {
    let line = lines.iter().find(|line| line.contains(text)).unwrap();
    // "text        (x,y) ...": the y of the text's origin.
    let at = line.split(',').nth(1).unwrap();
    at.split(')').next().unwrap().parse().unwrap()
}

/// `hinted(mode)` with a footer over the hint.
fn footed(mode: HintMode) -> NavigationScreen<'static, u8> {
    hinted(mode).footer(Text::new("Next Page"))
}

/// A footer and a hint show together: the content, the footer on the line
/// under it, and the hint under the footer; a hidden hint keeps no line.
#[test]
fn a_footer_sits_over_the_hint() {
    fresh();
    let (alone, alone_content) = shown(hinted(HintMode::Always), false);
    fresh();
    let (lines, content) = shown(footed(HintMode::Always), false);
    assert_eq!(
        hint_line(&lines),
        hint_line(&alone),
        "the hint keeps its place"
    );
    let footer = top(&lines, "\"Next Page\"");
    assert!(content.y() + content.height() < footer, "{lines:?}");
    assert!(footer < top(&lines, "\"Tap a cell\""), "{lines:?}");
    assert!(
        content.height() < alone_content.height(),
        "the footer takes room"
    );

    fresh();
    let (hidden, hidden_content) = shown(footed(HintMode::Hidden), false);
    assert!(top(&hidden, "\"Next Page\"") > footer, "no line is kept");
    assert!(hidden_content.height() > content.height());
}

/// A hint waiting for a stray tap keeps its line under the footer, and
/// shows there after one.
#[cfg(feature = "touch")]
#[test]
fn a_footer_keeps_the_waiting_hints_line_under_it() {
    fresh();
    let (lines, content) = shown(footed(HintMode::Always), false);
    fresh();
    let (waiting, waiting_content) = shown(footed(HintMode::AfterStrayTap), false);
    assert!(hint_line(&waiting).is_none(), "{waiting:?}");
    assert_eq!(top(&waiting, "\"Next Page\""), top(&lines, "\"Next Page\""));
    assert_eq!(waiting_content, content, "its line is kept");
    fresh();
    let (strayed, _) = shown(footed(HintMode::AfterStrayTap), true);
    assert_eq!(hint_line(&strayed), hint_line(&lines), "{strayed:?}");
}

/// What a screen gives its content is known before the screen is built,
/// with a footer and without: the room an app counts its rows in.
#[test]
fn the_content_size_is_known_before_the_screen_is_built() {
    use crate::layout::Modifiers;
    let footer = || Modifiers::<u8>::frame(Text::new("tabs"), NATURAL.height(75));

    fresh();
    let (_, content) = shown(NavigationScreen::new(probe(Text::new("x"))), false);
    assert_eq!(NavigationScreen::<u8>::content_size(), content.size);

    fresh();
    let (_, under) = shown(
        NavigationScreen::new(probe(Text::new("x"))).footer(footer()),
        false,
    );
    assert_eq!(
        NavigationScreen::<u8>::content_size_over(footer()),
        under.size
    );
    assert!(
        under.height() + 75 < content.height(),
        "the footer and a gap"
    );
}
