//! A bar without its title, and a selection beside it that is not a ring.

use super::Bar;
use crate::geometry::{Insets, Point, Rect};
use crate::host::{Font, Ink};
use crate::layout::SelectionStyle;
use crate::screen::navigation::NavigationScreen;
use crate::testing::{self, SIDE_PADDING};
use crate::view::{Interactions, Node, Trigger};
use crate::widgets::{BarButton, Text};

fn fresh() {
    testing::install();
    testing::reset();
}

fn shown(screen: NavigationScreen<u8>, focus: usize) -> (Vec<String>, Interactions<u8>) {
    let mut screen = testing::lower(screen);
    screen.measure(testing::screen());
    let mut out = Interactions::new(focus);
    screen.interactions(Point::ORIGIN, &mut out);
    screen.render(Point::ORIGIN);
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (lines, out)
}

/// The rule under the bar, as the navigation tests draw it.
const RULE: &str = "rect        (0,57 480x1) filled";

#[test]
fn a_bar_without_its_title_puts_the_detail_where_the_title_was() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x"))
        .detail("4:00 PM")
        .bar_title(false);
    let (lines, _) = shown(screen, 0);
    assert!(
        !lines.iter().any(|line| line.contains("\"Test\"")),
        "{lines:?}"
    );
    let detail = crate::join!("text        (", SIDE_PADDING, ",19) \"4:00 PM\"");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with(detail.as_str()) && line.contains("regular")),
        "{lines:?}"
    );
    assert!(lines.contains(&RULE.into()), "the rule stays");
}

#[test]
fn a_pushed_bar_without_its_title_keeps_the_way_back_and_puts_the_page_there() {
    fresh();
    testing::set_can_go_back(true);
    let paging = crate::Paging::new();
    let rows = (0..200).map(|number| Text::new(crate::join!("Row ", number)));
    let paged = crate::PagedView::new(paging.clone(), 4, rows);
    let screen = NavigationScreen::new(paged)
        .paging(paging.clone())
        .bar_title(false);
    let (lines, out) = shown(screen, 0);
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("line")).count(),
        3,
        "the arrow"
    );
    assert!(
        !lines.iter().any(|line| line.contains("\"Test\"")),
        "{lines:?}"
    );
    let after_arrow = SIDE_PADDING + Font::ui().line_height() + super::GAP;
    let page = crate::join!(
        "text        (",
        after_arrow,
        ",19) \"1/",
        paging.count(),
        "\""
    );
    assert!(
        lines.iter().any(|line| line.starts_with(page.as_str())),
        "{lines:?}"
    );
    let back = out
        .items()
        .iter()
        .find(|item| matches!(item.trigger, Trigger::Back))
        .expect("the way back is still a target");
    assert!(back.rect.contains(Point::new(SIDE_PADDING + 4, 28)));
}

#[test]
fn a_hidden_title_stays_hidden_whatever_the_order() {
    fresh();
    let screen = NavigationScreen::new(Text::new("x"))
        .bar_title(false)
        .title("Shelf");
    let (lines, _) = shown(screen, 0);
    assert!(
        !lines.iter().any(|line| line.contains("\"Shelf\"")),
        "{lines:?}"
    );
}

/// No title, no gap after it: the detail has the whole room the title had.
#[test]
fn a_detail_without_a_title_is_not_cut_by_a_gap() {
    fresh();
    let band = super::super::band();
    let wide = "wide ".repeat(200);
    let bar = Bar::new(false, true, "", Some(&wide), band.width());
    assert_eq!(bar.detail, band.width());
}

/// The way back is the arrow alone when the title is hidden: as wide as the
/// arrow and its gap, before the bar's reach.
#[test]
fn a_pushed_bar_without_its_title_goes_back_from_the_arrow() {
    fresh();
    let band = super::super::band();
    let line = Font::ui().line_height();
    let bare = Bar::new(true, true, "", None, band.width()).back_area(band.origin);
    let arrow = Rect::new(band.x(), band.y(), line + super::GAP, band.height());
    assert_eq!(bare, Some(super::bar_reach(arrow)));
    let titled = Bar::new(true, true, "Test", None, band.width())
        .back_area(band.origin)
        .unwrap();
    assert!(titled.width() > bare.unwrap().width());
}

#[cfg(feature = "inspect")]
#[test]
fn a_bar_reports_whether_its_title_is_shown() {
    let bar = |shown_: bool| {
        fresh();
        shown(NavigationScreen::new(Text::new("x")).bar_title(shown_), 0);
        testing::descriptions()
            .into_iter()
            .find(|report| report.kind == "bar")
            .unwrap()
    };
    let titled = bar(true);
    assert_eq!(
        (titled.label.as_str(), titled.prop("title")),
        ("Test", Some("shown"))
    );
    let bare = bar(false);
    assert_eq!(
        (bare.label.as_str(), bare.prop("title")),
        ("", Some("hidden"))
    );
}

/// Nothing touches the rule: a grey disc round a toolbar button stays 2 px
/// above it, as the ring does.
#[test]
fn a_filled_selection_stays_clear_of_the_rule() {
    fresh();
    crate::layout::set_theme_style(SelectionStyle::filled(Ink::Grey).offset(Insets::all(7)));
    let screen = NavigationScreen::new(Text::new("x")).toolbar([BarButton::help(2)]);
    let (lines, _) = shown(screen, 0);
    let band = lines
        .iter()
        .find(|line| line.ends_with("circle fill grey"))
        .unwrap_or_else(|| panic!("the band: {lines:?}"));
    let open = band.find('(').unwrap() + 1;
    let rect = &band[open..band.find(')').unwrap()];
    let (at, size) = rect.split_once(' ').unwrap();
    let top: i32 = at.split(',').nth(1).unwrap().parse().unwrap();
    let height: i32 = size.split('x').nth(1).unwrap().parse().unwrap();
    assert_eq!(
        top + height,
        55,
        "rows 55 and 56 stay clear of the rule at 57"
    );
}

/// A bar given less than no room, by a toolbar wider than the panel, cuts
/// its title to nothing rather than to a negative width.
#[test]
fn a_title_with_no_room_is_cut_to_nothing() {
    fresh();
    assert_eq!(super::fit_title(100, Some(50), -10, Font::ui()), 0);
    assert_eq!(super::fit_title(100, None, -10, Font::ui()), 0);
}

/// On a touchscreen the bar reaches from the panel's top edge to the rule,
/// and the way back out to the panel's left edge; a toolbar button reaches
/// half the spacing either side. Without one, what was drawn.
#[test]
fn the_bar_reaches_its_whole_strip_on_a_touchscreen() {
    fresh();
    let band = super::super::band();
    let arrow = Rect::new(band.x(), band.y(), 30, band.height());
    let button = Rect::new(band.right() - 40, band.y(), 40, band.height());

    #[cfg(feature = "touch")]
    {
        let side = crate::layout::CONTROL_SPACING / 2;
        let bottom = super::rule_y(band);
        assert_eq!(
            super::bar_reach(arrow),
            Rect::exact(0, 0, arrow.right() + side, bottom)
        );
        assert_eq!(
            super::bar_reach(button),
            Rect::exact(button.x() - side, 0, 40 + side * 2, bottom)
        );
    }

    testing::set_has_touchscreen(false);
    assert_eq!(super::bar_reach(arrow), arrow);
    assert_eq!(super::bar_reach(button), button);
}
