//! Tab bars, pages and placeholders, on the fake.

use super::*;
use crate::geometry::{Point, Size};
use crate::testing;
use crate::view::engine::Seal;
use crate::view::{InputMask, Interactions, Node, View};
use crate::widgets::{Button, Text};

fn drawn<M>(view: &mut impl Node<M>, offered: Size) -> Vec<String> {
    testing::install();
    testing::reset();
    view.measure(offered);
    view.render(Point::new(0, 100));
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

fn texts(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|line| line.starts_with("text"))
        .collect()
}

fn messages<M: Clone>(view: &mut impl Node<M>) -> Vec<(i32, M)> {
    declared(view, InputMask::TAP)
}

/// What `view` sends for input of `kind`, with where each region starts.
fn declared<M: Clone>(view: &mut impl Node<M>, kind: InputMask) -> Vec<(i32, M)> {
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
    let mut bar = testing::lower(TabBar::new(tabs(), Some(1)).on_select(|index| index));
    let lines = drawn::<usize>(&mut bar, Size::new(300, 400));
    // Icon 24, a third of a line, a small line 14; 8 above and below.
    assert_eq!(Node::<usize>::size(&bar).height, 24 + 5 + 14 + 16);
    // Two 146-wide cells, 8 apart: the titles centre in them.
    let texts = texts(&lines);
    assert!(
        texts[0].starts_with("text        (60,") && !texts[0].contains("bold"),
        "{texts:?}"
    );
    // The selected title keeps the others' weight: bold cut "Downloaded" to
    // "Download…" on the device's font, and the bar already marks it.
    assert!(
        texts[1].starts_with("text        (217,") && !texts[1].contains("bold"),
        "{texts:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line == "shape       (162,100 130x3) rect fill"),
        "{lines:?}"
    );
    let icons = lines
        .iter()
        .filter(|line| line.starts_with("image"))
        .count();
    assert_eq!(icons, 2, "each tab's own bitmap: {lines:?}");
    assert_eq!(messages(&mut bar), [(0, 0), (154, 1)]);
    let mut shown = testing::lower(TabBar::<usize>::new(tabs(), None));
    drawn::<usize>(&mut shown, Size::new(300, 400));
    assert!(
        messages(&mut shown).is_empty(),
        "no on_select, nothing to tap"
    );
}

/// What each cell of a bar of `count` declares at `width`: where it starts
/// and how wide it is.
fn cells(count: usize, width: i32) -> (Vec<(i32, i32)>, Vec<String>, i32) {
    use crate::widgets::{Image, Label};
    let tabs = (0..count).map(|_| Label::image(Image::new(&ICON, 24, 24), "T"));
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index));
    let lines = drawn::<usize>(&mut bar, Size::new(width, 400));
    let mut out = Interactions::new(usize::MAX);
    Node::<usize>::interactions(&mut bar, Point::new(0, 100), &mut out);
    let cells = out
        .items()
        .iter()
        .map(|item| (item.reach().x(), item.reach().width()));
    (cells.collect(), lines, Node::<usize>::size(&bar).width)
}

/// A width the cells cannot share evenly leaves its odd pixels after the
/// last cell, which is as wide as the others; the line still spans the bar.
#[test]
fn a_tab_bar_split_unevenly_keeps_its_cells_equal() {
    // 161 less two gaps of 8 is 145: three cells of 48, one pixel over.
    let (cells, lines, width) = cells(3, 161);
    assert_eq!(cells, [(0, 48), (56, 48), (112, 48)]);
    assert_eq!(width, 161);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("shape       (0,100 161x1) rect")),
        "{lines:?}"
    );
}

/// A cell narrower than a finger takes a tap as wide as one, as every
/// control does, centred on it.
#[test]
fn a_narrow_tab_takes_a_tap_a_finger_wide() {
    // 101 less two gaps is 85: cells of 28, each tap grown to 44.
    let (cells, _, _) = cells(3, 101);
    assert_eq!(cells, [(-8, 44), (28, 44), (64, 44)]);
}

/// A focused tab's mark keeps 2 px below the bar's line: the highlight
/// with no style set, and the ring with the ring preset.
#[test]
fn a_tab_bar_ring_stays_2_px_below_its_line() {
    use crate::layout::SelectionStyle;
    use crate::widgets::{Image, Label};
    let mark = |style: Option<SelectionStyle>, drawn: &str| {
        testing::install();
        testing::reset();
        if let Some(style) = style {
            crate::layout::set_theme_style(style);
        }
        let tabs = [
            Label::image(Image::new(&ICON, 24, 24), "A"),
            Label::image(Image::new(&ICON, 24, 24), "B"),
        ];
        let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index));
        Node::<usize>::measure(&mut bar, Size::new(300, 400));
        Node::<usize>::interactions(&mut bar, Point::new(0, 100), &mut Interactions::new(0));
        Node::<usize>::render(&bar, Point::new(0, 100));
        let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
        let mark = lines.into_iter().find(|line| line.contains(drawn));
        crate::layout::clear_selection_style();
        mark.unwrap()
    };
    let ring = mark(Some(SelectionStyle::ring()), "stroke=3");
    // 7 out at the sides, 5 in at the top: the line is row 100.
    assert!(ring.starts_with("shape       (-7,105 "), "{ring}");
    // The highlight: the cell's own sides, 5 in at the top.
    let plain = mark(None, "rounded=4 fill light-grey");
    assert!(plain.starts_with("shape       (0,105 "), "{plain}");
}

/// A tab bar reports which cell holds the focus, `-1` while none does.
#[cfg(feature = "inspect")]
#[test]
fn a_tab_bar_reports_its_focused_cell() {
    use crate::widgets::{Image, Label};
    let focused = |focus: usize, touch_only: bool| {
        testing::install();
        testing::reset();
        testing::set_has_keys(!touch_only);
        let tabs = (0..3).map(|_| Label::image(Image::new(&ICON, 24, 24), "T"));
        let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index));
        testing::install();
        testing::reset();
        Node::<usize>::measure(&mut bar, Size::new(300, 400));
        Node::<usize>::interactions(&mut bar, Point::ORIGIN, &mut Interactions::new(focus));
        Node::<usize>::render(&bar, Point::ORIGIN);
        let tabs = testing::descriptions()
            .into_iter()
            .find(|report| report.kind == "tabs");
        let props = tabs.unwrap().props;
        props
            .into_iter()
            .find(|(key, _)| key == "focused")
            .unwrap()
            .1
    };
    assert_eq!(focused(0, false), "0");
    assert_eq!(focused(2, false), "2");
    assert_eq!(focused(3, false), "-1", "past the bar");
    assert_eq!(
        focused(1, true),
        "1",
        "a cell is a stop on a touch-only board too"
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
    let rows = || (0..10).map(|number| Text::new(crate::join!("Row ", number)));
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
    let sent: Vec<Msg> = messages(&mut view)
        .into_iter()
        .map(|message| message.1)
        .collect();
    assert_eq!(sent, [Msg::On, Msg::Back], "the way on first");
    // Two arrows of three strokes; only the way on has a capsule.
    let strokes = lines.iter().filter(|line| line.starts_with("line")).count();
    assert_eq!(strokes, 6, "{lines:?}");
    let capsules: Vec<_> = lines
        .iter()
        .filter(|line| line.contains("capsule"))
        .collect();
    assert_eq!(capsules.len(), 1, "the way back is drawn plain: {lines:?}");
    assert!(
        capsules[0].contains("(243,160 "),
        "at the bottom, right: {capsules:?}"
    );
    // A swipe up turns on; on the first page nothing turns back.
    let up: Vec<Msg> = declared(&mut view, InputMask::SWIPE_UP)
        .into_iter()
        .map(|message| message.1)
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
        .map(|message| message.1)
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
    let mut empty = View::lower(
        ContentUnavailable::new("No Books", "Copy books.").action(Button::new("Open Files", 7)),
        Seal,
    );
    let lines = drawn::<i32>(&mut empty, Size::new(300, 400));
    // Title 17, sentence 17, button 40, 12 apart: 98, centred in 400.
    let texts = texts(&lines);
    assert!(
        texts[0].starts_with("text        (126,251) \"No Books\""),
        "{texts:?}"
    );
    assert_eq!(
        messages(&mut empty)
            .iter()
            .map(|message| message.1)
            .collect::<Vec<_>>(),
        [7]
    );
}

#[test]
fn a_loading_view_centres_its_message() {
    let lines = drawn::<()>(
        &mut View::lower(LoadingView::new("Wait"), Seal),
        Size::new(300, 400),
    );
    assert_eq!(
        texts(&lines)[0],
        "text        (138,291) \"Wait\" font=1003 regular"
    );
}

#[test]
fn spacing_counts_against_a_page_and_a_shrunk_column_pulls_the_page_back() {
    let paging = Paging::new();
    let rows = |count: u32| (0..count).map(|number| Text::new(crate::join!("Row ", number)));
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
    assert!(
        lines.iter().any(|line| line.contains("\"Row 0\"")),
        "{lines:?}"
    );
}

mod arrows;
mod cells;
mod status;
