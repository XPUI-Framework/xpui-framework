//! The bar, the toolbar and the footer, on the fake's 480×800 panel.

use super::NavigationScreen;
use crate::geometry::{Point, Rect};
use crate::host::Ink;
use crate::layout::Modifiers;
use crate::testing::{self, CONTENT_BOTTOM, CONTENT_TOP, SCREEN_WIDTH, SIDE_PADDING};
use crate::view::{InputMask, Interactions, Node, Trigger};
use crate::widgets::{BarButton, Button, Pen, Text};

mod probe;
pub(super) use probe::{placed, probe};

/// Lays `screen` out over the whole panel; the draw log and what it declared.
fn shown(screen: NavigationScreen<u8>) -> (Vec<String>, Interactions<u8>) {
    let mut screen = testing::lower(screen);
    screen.measure(testing::screen());
    let mut out = Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    screen.render(Point::ORIGIN);
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (lines, out)
}

fn fresh() {
    testing::install();
    testing::reset();
}

/// The full-width rule under a 40-px bar 8 px from the top, 2 px below
/// where a toolbar button's focus ring reaches (7 px out).
const RULE: &str = "rect        (0,57 480x1) filled";

/// Where content starts under a ruled bar: 2 px below the rule, plus the
/// reach of a focus ring round its first row.
const RULED_TOP: i32 = 57 + 1 + 2 + 7;

#[test]
fn a_root_bar_is_a_bold_title_and_a_detail_over_a_rule() {
    fresh();
    let (lines, out) = shown(NavigationScreen::new(Text::new("x")).detail("3 of 8"));
    assert!(
        lines.contains(&"text        (16,19) \"Test\" font=1003 bold".into()),
        "{lines:?}"
    );
    // "Test" is 24 wide, then two spaces.
    assert!(
        lines.contains(&"text        (52,19) \"3 of 8\" font=1003 regular".into()),
        "{lines:?}"
    );
    assert!(lines.contains(&RULE.into()), "ruled by default");
    assert!(
        out.items()
            .iter()
            .all(|item| !matches!(item.trigger, Trigger::Back))
    );
}

/// The screen standards write a bar as `Shelf 1  3 of 7 plants`: the detail,
/// and a page in its place, stand two spaces of the bar's face after the
/// title (12 px in the fake's 6-px face), not the 8-px gap the arrow and the
/// toolbar keep.
#[test]
fn the_detail_and_the_page_stand_two_spaces_after_the_title() {
    fresh();
    let two_spaces = crate::host::Font::ui().text_width("  ");
    assert_eq!(two_spaces, 12);
    // "Test" is 24 wide.
    let after_title = SIDE_PADDING + 24 + two_spaces;
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).detail("3 of 8"));
    let detail = crate::join!("text        (", after_title, ",19) \"3 of 8\"");
    assert!(
        lines.iter().any(|line| line.starts_with(detail.as_str())),
        "{lines:?}"
    );

    fresh();
    let paging = crate::Paging::new();
    let rows = (0..200).map(|number| Text::new(crate::join!("Row ", number)));
    let paged = crate::PagedView::new(paging.clone(), 4, rows);
    let (lines, _) = shown(NavigationScreen::new(paged).paging(paging.clone()));
    let page = crate::join!(
        "text        (",
        after_title,
        ",19) \"1/",
        paging.count(),
        "\""
    );
    assert!(
        lines.iter().any(|line| line.starts_with(page.as_str())),
        "{lines:?}"
    );
}

#[test]
fn a_bar_can_go_without_its_rule_and_the_content_moves_up() {
    fresh();
    shown(NavigationScreen::new(probe(Text::new("x"))));
    assert_eq!(placed().y(), RULED_TOP);

    fresh();
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).bar_rule(false));
    assert!(!lines.contains(&RULE.into()), "{lines:?}");
    shown(NavigationScreen::new(probe(Text::new("x"))).bar_rule(false));
    assert_eq!(placed().y(), CONTENT_TOP);

    fresh();
    testing::set_can_go_back(true);
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).bar_rule(false));
    assert!(!lines.contains(&RULE.into()), "a pushed screen too");
}

#[test]
fn a_pushed_bar_leads_with_the_way_back_and_a_rule() {
    fresh();
    testing::set_can_go_back(true);
    let (lines, out) = shown(NavigationScreen::new(Text::new("x")).detail("hidden"));
    assert!(lines.contains(&RULE.into()), "{lines:?}");
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("line")).count(),
        3,
        "the arrow"
    );
    assert!(
        !lines.iter().any(|line| line.contains("hidden")),
        "no detail on a pushed screen"
    );
    let back = out
        .items()
        .iter()
        .find(|item| matches!(item.trigger, Trigger::Back))
        .expect("the back button is declared");
    assert!(back.rect.contains(Point::new(SIDE_PADDING + 4, 28)));

    testing::reset();
    testing::set_can_go_back(true);
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).back_button(false));
    let arrow =
        |lines: &[String]| lines.iter().filter(|line| line.starts_with("line")).count() == 3;
    assert!(!arrow(&lines), "forced off");
    assert!(lines.contains(&RULE.into()), "the rule stays");
    testing::reset();
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).back_button(true));
    assert!(arrow(&lines), "forced on");
}

/// A glyph for tests: one line, corner to corner of the square it is
/// handed, so where it is drawn is where the glyph was placed.
pub(super) fn slash(pen: &Pen, bounds: Rect) {
    let far = Point::new(bounds.right(), bounds.bottom());
    pen.line(bounds.origin, far, 1, Ink::Black);
}

/// Three buttons in the bar, sending 1, 2 and 3.
fn three_icons() -> [BarButton<'static, u8>; 3] {
    [1, 2, 3].map(|number| BarButton::new(slash, "Act", number))
}

#[test]
fn the_toolbar_is_its_icons_right_aligned_after_the_content() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x").on_tap(9)).toolbar(three_icons());
    let (lines, out) = shown(screen);
    let glyphs: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("line"))
        .collect();
    // Each button is the bar's 40 square, the glyph 24 in its middle; three
    // with two 9-px gaps, so a focus ring (7 px out) stays 2 px clear of
    // the next button, the last ending 16 px from the panel's edge. Each
    // glyph's line is two hairlines side by side: a glyph is 2 px wide.
    assert_eq!(glyphs.len(), 6, "{lines:?}");
    assert_eq!(*glyphs[0], "line        (334,15) -> (358,39)");
    assert_eq!(*glyphs[1], "line        (334,16) -> (358,40)");
    assert_eq!(*glyphs[5], "line        (432,16) -> (456,40)");
    assert!(
        !lines.iter().any(|line| line.contains("capsule")),
        "no capsule in the bar: {lines:?}"
    );
    let sends: Vec<_> = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .map(|item| item.trigger.resolve(item.rect, 0).unwrap())
        .collect();
    assert_eq!(
        sends,
        [9, 1, 2, 3],
        "the content first, then the toolbar in order"
    );
}

#[test]
fn a_hint_is_centred_under_the_content_which_gives_it_room() {
    fresh();
    let (lines, _) = shown(NavigationScreen::new(Text::new("x")).hint("Tap a cell"));
    // 10 characters of 5 px, 14 high, centred on 480, ending 9 px above the
    // content's bottom: 2 px clear of where a focus ring (7 px) would reach.
    let at = format!(
        "text        (215,{}) \"Tap a cell\" font=1004 regular",
        CONTENT_BOTTOM - 9 - 14
    );
    assert!(lines.contains(&at), "{lines:?}");

    fresh();
    shown(NavigationScreen::new(probe(crate::widgets::Rectangle::new())).hint("Go"));
    let content = placed();
    assert_eq!(
        content,
        Rect::new(
            SIDE_PADDING,
            RULED_TOP,
            SCREEN_WIDTH - 2 * SIDE_PADDING,
            CONTENT_BOTTOM - RULED_TOP - 14 - 9 - testing::VERTICAL_SPACING
        )
    );
}

#[test]
fn a_dialog_in_the_content_leaves_the_bar_dead_and_covers_the_footer() {
    fresh();
    let content = Text::new("Board").confirmation_dialog(
        true,
        "Start Over?",
        ["Yes", "No"],
        |index| index as u8,
        9,
    );
    let screen = NavigationScreen::new(content)
        .toolbar([BarButton::help(7)])
        .hint("Pick one.");
    let (lines, out) = shown(screen);
    let sent: Vec<u8> = out
        .items()
        .iter()
        .filter_map(|item| item.trigger.resolve(item.rect, item.rect.x()))
        .collect();
    assert_eq!(sent, [0, 1], "only the dialog's choices: {sent:?}");
    let at = |needle: &str| lines.iter().position(|line| line.contains(needle)).unwrap();
    assert!(
        at("\"Pick one.\"") < at("\"Start Over?\""),
        "the dialog is drawn over the hint"
    );
}

/// The rows each `shape` line covers, as `(top, bottom)` exclusive.
fn shape_rows(lines: &[String]) -> Vec<(i32, i32)> {
    lines
        .iter()
        .filter(|line| line.starts_with("shape"))
        .map(|line| {
            let open = line.find('(').unwrap() + 1;
            let rect = &line[open..line.find(')').unwrap()];
            let (at, size) = rect.split_once(' ').unwrap();
            let y: i32 = at.split(',').nth(1).unwrap().parse().unwrap();
            let height: i32 = size.split('x').nth(1).unwrap().parse().unwrap();
            (y, y + height)
        })
        .collect()
}

#[test]
fn nothing_touches_the_rule_not_even_a_focus_ring() {
    // The rule is row 57; rows 55-56 and 58-59 stay clear, whichever of the
    // content's button (focus 0) and the toolbar's (focus 1) is ringed.
    for focus in [0, 1] {
        fresh();
        testing::set_can_go_back(true);
        let mut screen = testing::lower(
            NavigationScreen::new(Button::new("Go", 1u8)).toolbar([BarButton::help(2)]),
        );
        screen.measure(testing::screen());
        let mut out = Interactions::new(focus);
        screen.interactions(Point::ORIGIN, &mut out);
        screen.render(Point::ORIGIN);
        let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
        assert!(lines.contains(&RULE.into()), "{lines:?}");
        let rows = shape_rows(&lines);
        // The content's capsule, a focus ring, and the `?`'s ring and dot.
        assert_eq!(rows.len(), 4, "{lines:?}");
        for (top, bottom) in rows {
            assert!(
                bottom <= 55 || top >= 60,
                "rows {top}..{bottom} near the rule: {lines:?}"
            );
        }
    }
}

#[test]
fn a_button_in_the_footer_keeps_its_ring_clear_of_the_hints_line() {
    fresh();
    crate::layout::set_theme_style(crate::layout::SelectionStyle::ring());
    let mut screen =
        testing::lower(NavigationScreen::new(Text::new("x")).footer(Button::new("Done", 1u8)));
    screen.measure(testing::screen());
    let mut out = Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    screen.render(Point::ORIGIN);
    let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    let rows = shape_rows(&lines);
    assert_eq!(rows.len(), 2, "the button and its ring: {lines:?}");
    let lowest = rows.iter().map(|&(_, bottom)| bottom).max().unwrap();
    assert_eq!(lowest, CONTENT_BOTTOM - 2, "2 px clear of the hints line");
}

/// With no footer, the content's own last control keeps its ring clear of
/// the hints line too: a button pushed to the bottom of the content area.
#[test]
fn a_button_at_the_bottom_of_the_content_keeps_its_ring_clear_of_the_hints_line() {
    fresh();
    crate::layout::set_theme_style(crate::layout::SelectionStyle::ring());
    let content = crate::layout::VStack::new(0)
        .push(crate::layout::Spacer::new())
        .push(Button::new("Last", 1u8));
    let mut screen = testing::lower(NavigationScreen::new(content));
    screen.measure(testing::screen());
    let mut out = Interactions::new(0);
    screen.interactions(Point::ORIGIN, &mut out);
    screen.render(Point::ORIGIN);
    let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    let rows = shape_rows(&lines);
    assert_eq!(rows.len(), 2, "the button and its ring: {lines:?}");
    let lowest = rows.iter().map(|&(_, bottom)| bottom).max().unwrap();
    assert_eq!(lowest, CONTENT_BOTTOM - 2, "2 px clear of the hints line");
}

#[test]
fn under_paging_the_way_back_ends_where_the_cut_title_does() {
    fresh();
    testing::set_can_go_back(true);
    let paging = crate::Paging::new();
    let rows = (0..200).map(|number| Text::new(crate::join!("Row ", number)));
    let screen = NavigationScreen::new(crate::PagedView::new(paging.clone(), 4, rows))
        // 77 characters of 6 px: wider than the 448-px band.
        .title("A title far too long to fit beside anything in the bar, on any panel at all")
        .paging(paging.clone());
    let (lines, out) = shown(screen);
    assert!(paging.count() > 1, "pages to show");
    let page = crate::join!("\"1/", paging.count(), "\"");
    let page_x = testing::ops_log()
        .iter()
        .find(|op| op.to_line().contains(page.as_str()))
        .and_then(|op| match op {
            testing::DrawOp::Text { origin, .. } => Some(origin.x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the page is drawn: {lines:?}"));
    let back = out
        .items()
        .iter()
        .find(|item| matches!(item.trigger, Trigger::Back))
        .expect("the back button is declared");
    // The title stops a gap short of the page; so does the way back.
    assert!(
        back.rect.right() <= page_x - super::bar::GAP,
        "back {:?} reaches the page at {page_x}",
        back.rect
    );
}

/// A theme whose spacing is tighter than a focus ring's reach: the footer
/// still stands a control's spacing under the content, so a ring on either
/// stays clear of the other.
#[test]
fn a_footer_keeps_a_controls_spacing_under_a_tight_theme() {
    fresh();
    testing::set_metric(crate::host::ThemeMetric::VerticalSpacing, 4);
    shown(NavigationScreen::new(probe(crate::widgets::Rectangle::new())).hint("Go"));
    let content = placed();
    // The hint is 14 high and ends 9 px above the content's bottom.
    let gap = CONTENT_BOTTOM - 9 - 14 - content.bottom();
    assert_eq!(gap, crate::CONTROL_SPACING, "not the theme's 4");
}

mod popup;
mod ring;
mod toolbar;

/// The chrome round the content, the bar, the hints and what places them,
/// is held inline rather than boxed: building and lowering a screen puts
/// on the heap only what it is given, the content's box and the footer's.
#[test]
fn lowering_a_screen_puts_nothing_of_its_own_on_the_heap() {
    use crate::testing::allocations::allocations;
    fresh();
    let (content, footer) = (Text::new("Body"), Text::new("Foot"));
    let (title, detail) = (String::from("Title"), String::from("detail"));
    let counted = allocations(|| {
        let screen = NavigationScreen::<u8>::new(content)
            .title(title)
            .detail(detail)
            .footer(footer);
        drop(testing::lower(screen));
    });
    assert_eq!(counted, 2, "the chrome must not box itself");
}

mod footer;
mod sizes;
