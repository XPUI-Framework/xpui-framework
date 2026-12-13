//! A lazy stack lays its rows out as a `VStack` of the same rows does, to the
//! pixel, wherever it is scrolled, building only the rows in sight.

use core::cell::Cell;
use std::format;
use std::string::String;
use std::vec::Vec;

use super::LazyVStack;
use crate::geometry::{Point, Size};
use crate::layout::{ForEach, Modifiers, NATURAL, ScrollView, VStack};
use crate::testing;
use crate::view::{Interactions, NO_FOCUS, Node, View};
use crate::widgets::Text;

/// Row `row`'s height: three heights in turn, so a row's place is found by
/// measuring the rows above it, not by multiplying.
fn height(row: usize) -> i32 {
    [30, 47, 64][row % 3]
}

/// Row `row`: its label in a frame of its height, sending its index.
fn row(label: &str, row: usize) -> impl View<usize> + '_ {
    Modifiers::<usize>::frame(Text::new(label), NATURAL.width(120).height(height(row))).on_tap(row)
}

/// Every label drawn by walking and painting `view` scrolled `offset`
/// down, with where it was drawn.
fn painted(view: &mut impl Node<usize>, offset: i32) -> Vec<(String, i32)> {
    testing::reset();
    super::begin_layout();
    view.measure(Size::new(480, 800));
    let mut table = Interactions::new(NO_FOCUS).scrolled(offset);
    view.interactions(Point::ORIGIN, &mut table);
    view.render(Point::ORIGIN);
    testing::drawn_text()
        .into_iter()
        .map(|(_, y, text, _, _)| (text, y))
        .collect()
}

/// **Exactly where a `VStack` puts them**: rows of three heights, scrolled
/// down, further, back and to the end, drawn where the eager stack draws
/// them, every one of them that is in sight. The first frame measures every
/// row; each after it builds those in sight, twice, and those it scrolled
/// past, once.
#[test]
fn rows_land_where_a_vstack_puts_them() {
    testing::install();
    let labels: Vec<String> = (0..300).map(|index| format!("row {index}")).collect();
    let built = Cell::new(0);
    let mut was: Option<i32> = None;
    for offset in [0, 500, 2100, 700, 0, 9000, 40_000, 3] {
        let mut eager = ScrollView::new(
            VStack::new(4).extend(
                labels
                    .iter()
                    .enumerate()
                    .map(|(index, label)| row(label, index)),
            ),
        );
        let mut lazy = ScrollView::new(LazyVStack::new(
            4,
            ForEach::new(0..labels.len(), |index| {
                built.set(built.get() + 1);
                row(&labels[index], index)
            }),
        ));
        let eager = painted(&mut eager, offset);
        built.set(0);
        let lazy = painted(&mut lazy, offset);
        assert!(!lazy.is_empty(), "rows drawn at {offset}");
        let in_sight: Vec<_> = eager.iter().filter(|drawn| lazy.contains(drawn)).collect();
        assert_eq!(
            in_sight.len(),
            lazy.len(),
            "at {offset}: {lazy:?} against {eager:?}"
        );
        // A label any of whose 17 px is on the panel is in a row in sight.
        let visible = |(_, y): &&(String, i32)| (-16..800).contains(y);
        assert!(
            eager
                .iter()
                .filter(visible)
                .all(|drawn| lazy.contains(drawn)),
            "every row in sight is drawn at {offset}"
        );
        let at = offset.min(15_000);
        if let Some(was) = was {
            let passed = (at - was).unsigned_abs() as usize / 30;
            let bound = passed + 2 * (800 / 30 + 2) + 2;
            assert!(
                built.get() <= bound,
                "{} rows built at {offset}, {bound} at most",
                built.get()
            );
        }
        was = Some(at);
    }
}

/// Outside a scroll view it builds every row, still one at a time, and is
/// the size of the stack it stands for.
#[test]
fn outside_a_scroll_view_every_row_is_there() {
    testing::install();
    testing::reset();
    let labels: Vec<String> = (0..7).map(|index| format!("row {index}")).collect();
    let mut eager = VStack::new(2).extend(
        labels
            .iter()
            .enumerate()
            .map(|(index, label)| row(label, index)),
    );
    let mut lazy = Node::<usize>::into_box(View::lower(
        LazyVStack::new(2, ForEach::new(0..7, |index| row(&labels[index], index))),
        crate::view::engine::Seal,
    ));
    eager.measure(Size::new(480, 800));
    lazy.measure(Size::new(480, 800));
    assert_eq!(lazy.size(), eager.size());
    let mut table = Interactions::new(NO_FOCUS);
    lazy.interactions(Point::ORIGIN, &mut table);
    assert_eq!(table.focusables().count(), 7, "every row declared");
}

/// A row with a stop more than the first would move focus to another row's
/// control: a test build stops there.
#[test]
#[should_panic(expected = "focus stops")]
fn every_row_has_the_stops_the_first_has() {
    testing::install();
    testing::reset();
    let mut lazy = ScrollView::new(LazyVStack::new(
        0,
        ForEach::new(0..3, |index| {
            let extra = (index == 1).then(|| Text::new("more").on_tap(99));
            VStack::new(0)
                .push(Text::new("row").on_tap(index))
                .push(extra)
        }),
    ));
    painted(&mut lazy, 0);
}

/// Rows that report an unbounded height, as a `Spacer` in a `ScrollView`
/// does, add up to the largest height there is rather than wrapping into a
/// negative one, measured or scrolled through.
#[test]
fn tall_rows_add_up_without_wrapping() {
    testing::install();
    testing::reset();
    let tall = |index: usize| row("tall", index).frame(NATURAL.height(1 << 24));
    let mut lazy = Node::<usize>::into_box(View::lower(
        LazyVStack::new(2, ForEach::new(0..300, tall)),
        crate::view::engine::Seal,
    ));
    lazy.measure(Size::new(480, 800));
    // The largest height, less the spacing after the last row.
    assert_eq!(lazy.size().height, i32::MAX - 2);
    let mut scrolled = ScrollView::new(LazyVStack::new(2, ForEach::new(0..300, tall)));
    let drawn = painted(&mut scrolled, i32::MAX - 800);
    assert!(!drawn.is_empty(), "the rows scrolled to are drawn");
}

/// A row far below tall rows starts at the largest height there is, not
/// wrapped above the stack's top: where the focused row past those in
/// sight is placed.
#[test]
fn a_row_past_tall_rows_starts_without_wrapping() {
    testing::install();
    let tall = |index: usize| row("tall", index).frame(NATURAL.height(1 << 24));
    let lazy = LazyVStack::new(2, ForEach::new(0..300, tall));
    assert_eq!(lazy.top_of::<usize, _>(299, 0, 0), i32::MAX);
}

/// Three rows of `height`, every shelf's rows made by one closure.
fn shelf(height: i32) -> impl View<usize> {
    LazyVStack::new(
        0,
        ForEach::new(0..3, move |index| {
            row("shelf", index).frame(NATURAL.height(height))
        }),
    )
}

/// Two stacks one helper makes, with the same rows and width, are two
/// places: the second is not laid out where the first was.
#[test]
fn two_stacks_one_helper_makes_keep_two_places() {
    testing::install();
    testing::reset();
    let mut shelves = Node::<usize>::into_box(View::lower(
        VStack::new(0).push(shelf(30)).push(shelf(60)),
        crate::view::engine::Seal,
    ));
    for _ in 0..2 {
        super::begin_layout();
        shelves.measure(Size::new(480, 800));
        assert_eq!(shelves.size().height, 3 * 30 + 3 * 60);
    }
}

/// **Several stacks in one scroll view keep their rows in place**: a short
/// stack scrolled out of sight above, frame after frame, and back again, and
/// a long one below it holding focus, both of rows of three heights, draw
/// every row where a `VStack` of the same rows does. A stack every row of
/// which is above the band keeps where its end is; the frames after it must
/// not start its rows lower each time.
#[test]
fn stacks_scrolled_past_keep_their_rows_in_place() {
    testing::install();
    testing::reset();
    let short: Vec<String> = (0..2).map(|index| format!("short {index}")).collect();
    let long: Vec<String> = (0..40).map(|index| format!("long {index}")).collect();
    // Focus on the long stack's sixth row: after the short stack's two.
    let focus = short.len() + 5;
    for offset in [0, 600, 1200, 1800, 700, 0, 300] {
        let mut eager = ScrollView::new(
            VStack::new(16)
                .push(
                    VStack::new(4).extend(
                        short
                            .iter()
                            .enumerate()
                            .map(|(index, label)| row(label, index)),
                    ),
                )
                .push(
                    VStack::new(4).extend(
                        long.iter()
                            .enumerate()
                            .map(|(index, label)| row(label, index)),
                    ),
                ),
        );
        let mut lazy = ScrollView::new(
            VStack::new(16)
                .push(LazyVStack::new(
                    4,
                    ForEach::new(0..short.len(), |index| row(&short[index], index)),
                ))
                .push(LazyVStack::new(
                    4,
                    ForEach::new(0..long.len(), |index| row(&long[index], index)),
                )),
        );
        let eager = painted_focused(&mut eager, offset, focus);
        let lazy = painted_focused(&mut lazy, offset, focus);
        assert!(!lazy.is_empty(), "rows drawn at {offset}");
        for drawn in &lazy {
            assert!(
                eager.contains(drawn),
                "at {offset}: {drawn:?} is not where a VStack draws it: {lazy:?}"
            );
        }
        let visible = |(_, y): &&(String, i32)| (-16..800).contains(y);
        assert!(
            eager
                .iter()
                .filter(visible)
                .all(|drawn| lazy.contains(drawn)),
            "every row in sight is drawn at {offset}: {lazy:?}"
        );
        let focused = format!("long {}", focus - short.len());
        assert!(
            lazy.iter().any(|(label, _)| *label == focused),
            "the focused row is walked at {offset}"
        );
    }
}

/// [`painted`], with focus on stop `focus`.
fn painted_focused(view: &mut impl Node<usize>, offset: i32, focus: usize) -> Vec<(String, i32)> {
    testing::reset();
    super::begin_layout();
    view.measure(Size::new(480, 800));
    let mut table = Interactions::new(focus).scrolled(offset);
    view.interactions(Point::ORIGIN, &mut table);
    view.render(Point::ORIGIN);
    testing::drawn_text()
        .into_iter()
        .map(|(_, y, text, _, _)| (text, y))
        .collect()
}
