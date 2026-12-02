//! Tab bars, pages, placeholders and the status line, on the fake.

use super::*;
use crate::geometry::{Point, Size};
use crate::testing;
use crate::view::{InputMask, Interactions, View};
use crate::widgets::{PushButton, Text};

fn drawn<M>(view: &mut impl View<M>, offered: Size) -> Vec<String> {
    testing::install();
    testing::reset();
    view.measure(offered);
    view.render(Point::new(0, 100));
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

fn texts(lines: &[String]) -> Vec<&String> {
    lines.iter().filter(|l| l.starts_with("text")).collect()
}

fn messages<M: Clone>(view: &mut impl View<M>) -> Vec<(i32, M)> {
    declared(view, InputMask::TAP)
}

/// What `view` sends for input of `kind`, with where each region starts.
fn declared<M: Clone>(view: &mut impl View<M>, kind: InputMask) -> Vec<(i32, M)> {
    let mut out = Interactions::new(usize::MAX);
    view.interactions(Point::new(0, 100), &mut out);
    out.items()
        .iter()
        .filter(|item| item.mask.contains(kind))
        .filter_map(|item| {
            Some((
                item.rect.x(),
                item.trigger.resolve(item.rect, item.rect.x())?,
            ))
        })
        .collect()
}

static ICON: [u8; 3 * 24] = [0xff; 3 * 24];

#[test]
fn a_tab_bar_splits_its_width_with_gaps_and_sends_each_cells_index() {
    use crate::widgets::{Image, Label};
    let tabs = || {
        [
            Label::image(Image::new(&ICON, 24, 24), "Files"),
            Label::image(Image::new(&ICON, 24, 24), "Opds"),
        ]
    };
    let mut bar = TabBar::new(tabs(), Some(1)).on_select(|index| index);
    let lines = drawn::<usize>(&mut bar, Size::new(300, 400));
    // Icon 24, a third of a line, a small line 14; 8 above and below.
    assert_eq!(View::<usize>::size(&bar).height, 24 + 5 + 14 + 16);
    // Two 146-wide cells, 8 apart: the titles centre in them.
    let texts = texts(&lines);
    assert!(
        texts[0].starts_with("text        (60,") && !texts[0].contains("bold"),
        "{texts:?}"
    );
    assert!(
        texts[1].starts_with("text        (217,") && texts[1].contains("bold"),
        "{texts:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l == "rect        (162,100 130x3) filled"),
        "{lines:?}"
    );
    let icons = lines.iter().filter(|l| l.starts_with("image")).count();
    assert_eq!(icons, 2, "each tab's own bitmap: {lines:?}");
    assert_eq!(messages(&mut bar), [(0, 0), (154, 1)]);
    let mut shown = TabBar::<usize>::new(tabs(), None);
    drawn::<usize>(&mut shown, Size::new(300, 400));
    assert!(
        messages(&mut shown).is_empty(),
        "no on_select, nothing to tap"
    );
}

#[test]
fn a_paged_view_breaks_where_the_next_item_would_not_fit() {
    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Back,
        On,
    }
    let paging = Paging::new();
    let rows = || (0..10).map(|n| Text::new(crate::join!("Row ", n)));
    // Rows 17 high, 3 apart; 100 high less the 40 high buttons and a gap: 57.
    let mut view = PagedView::new(paging.clone(), 3, rows()).turns(Msg::Back, Msg::On);
    let lines = drawn::<Msg>(&mut view, Size::new(300, 100));
    assert_eq!(
        paging.count(),
        4,
        "three rows a page: 17 + 3 + 17 + 3 + 17 <= 57"
    );
    let shown = texts(&lines);
    assert!(
        shown[0].contains("\"Row 0\"") && shown[1].contains("\"Row 1\""),
        "{shown:?}"
    );
    assert_eq!(
        shown.len(),
        3,
        "no words of its own: the bar shows the page"
    );
    // Both ways are there on every page, so the focus order never moves.
    let sent: Vec<Msg> = messages(&mut view).into_iter().map(|m| m.1).collect();
    assert_eq!(sent, [Msg::On, Msg::Back], "the way on first");
    // Two arrows of three strokes; only the way on has a capsule.
    let strokes = lines.iter().filter(|l| l.starts_with("line")).count();
    assert_eq!(strokes, 6, "{lines:?}");
    let capsules: Vec<_> = lines.iter().filter(|l| l.contains("capsule")).collect();
    assert_eq!(capsules.len(), 1, "the way back is drawn plain: {lines:?}");
    assert!(
        capsules[0].contains("(243,160 "),
        "at the bottom, right: {capsules:?}"
    );
    // A swipe up turns on; on the first page nothing turns back.
    let up: Vec<Msg> = declared(&mut view, InputMask::SWIPE_UP)
        .into_iter()
        .map(|m| m.1)
        .collect();
    assert_eq!(up, [Msg::On]);
    assert!(declared(&mut view, InputMask::SWIPE_DOWN).is_empty());

    assert!(paging.next());
    let mut view = PagedView::new(paging.clone(), 3, rows()).turns(Msg::Back, Msg::On);
    let lines = drawn::<Msg>(&mut view, Size::new(300, 100));
    let page = texts(&lines);
    assert!(page[0].contains("\"Row 3\""), "{lines:?}");
    assert_eq!(messages(&mut view).len(), 2, "both ways from a middle page");
    let down: Vec<Msg> = declared(&mut view, InputMask::SWIPE_DOWN)
        .into_iter()
        .map(|m| m.1)
        .collect();
    assert_eq!(down, [Msg::Back], "a swipe down turns back");
    while paging.next() {}
    assert_eq!(paging.page(), 3, "next stops at the last page");
}

#[test]
fn a_paged_view_that_fits_shows_no_page_line() {
    let paging = Paging::new();
    let mut view = PagedView::<()>::new(paging.clone(), 3, [Text::new("Only")]);
    let lines = drawn::<()>(&mut view, Size::new(300, 100));
    assert_eq!(paging.count(), 1);
    assert_eq!(texts(&lines).len(), 1, "{lines:?}");
    assert!(
        declared(&mut view, InputMask::SWIPE_UP).is_empty(),
        "nothing to swipe to"
    );
}

#[test]
fn content_unavailable_centres_its_parts_and_offers_its_action() {
    let mut empty =
        ContentUnavailable::new("No Books", "Copy books.").action(PushButton::new("Open Files", 7));
    let lines = drawn::<i32>(&mut empty, Size::new(300, 400));
    // Title 17, sentence 17, button 40, 12 apart: 98, centred in 400.
    let texts = texts(&lines);
    assert!(
        texts[0].starts_with("text        (126,251) \"No Books\""),
        "{texts:?}"
    );
    assert_eq!(
        messages(&mut empty).iter().map(|m| m.1).collect::<Vec<_>>(),
        [7]
    );
}

#[test]
fn a_loading_view_centres_its_message() {
    let lines = drawn::<()>(&mut LoadingView::new("Wait"), Size::new(300, 400));
    assert_eq!(
        texts(&lines)[0],
        "text        (138,291) \"Wait\" font=1003 regular"
    );
}

#[test]
fn the_status_line_says_only_what_it_was_given() {
    use crate::widgets::ClockFormat::{TwelveHour, TwentyFourHour};
    assert_eq!(StatusText::new().clock(0, 5, TwelveHour).text(), "12:05 AM");
    assert_eq!(
        StatusText::new()
            .clock(12, 0, TwelveHour)
            .battery(140)
            .text(),
        "12:00 PM  100%"
    );
    assert_eq!(
        StatusText::new().clock(0, 5, TwentyFourHour).text(),
        "00:05"
    );
    assert_eq!(
        StatusText::new().clock(21, 41, TwentyFourHour).text(),
        "21:41"
    );
    assert_eq!(StatusText::new().battery(7).text(), "7%");
    assert_eq!(StatusText::new().text(), "");
}

#[test]
fn spacing_counts_against_a_page_and_a_shrunk_column_pulls_the_page_back() {
    let paging = Paging::new();
    let rows = |count: u32| (0..count).map(|n| Text::new(crate::join!("Row ", n)));
    // Two rows are 17 + 20 + 17 = 54: over 45 with the gap, under it without.
    let mut view = PagedView::<()>::new(paging.clone(), 20, rows(2));
    drawn::<()>(&mut view, Size::new(300, 45));
    assert_eq!(
        paging.count(),
        2,
        "the gap between them is part of the page"
    );
    while paging.next() {}
    // The column shrinks under the last page: it shows the last there is.
    let mut view = PagedView::<()>::new(paging.clone(), 20, rows(1));
    let lines = drawn::<()>(&mut view, Size::new(300, 60));
    assert_eq!((paging.page(), paging.count()), (0, 1));
    assert!(lines.iter().any(|l| l.contains("\"Row 0\"")), "{lines:?}");
}

#[test]
fn the_status_line_draws_its_one_line_and_nothing_when_empty() {
    let lines = drawn::<()>(&mut StatusText::new().battery(87), Size::new(300, 100));
    assert_eq!(lines, ["text        (0,100) \"87%\" font=1003 regular"]);
    let mut empty = StatusText::new();
    assert!(drawn::<()>(&mut empty, Size::new(300, 100)).is_empty());
    assert_eq!(View::<()>::size(&empty), Size::ZERO);
}
