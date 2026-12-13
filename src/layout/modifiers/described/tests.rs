//! What a report sends: its kind, label and states, in order, and nothing
//! from inside a report that stands for its whole view.

use super::Description;
use crate::View;
use crate::geometry::{Point, Size};
use crate::layout::Modifiers;
use crate::testing::{self, Node};
use crate::widgets::Text;

/// The kind and label of every report drawn by `view`, in order.
fn reported(view: impl View<()>) -> Vec<(String, String)> {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(Size::new(200, 200));
    node.render(Point::ORIGIN);
    testing::descriptions()
        .into_iter()
        .map(|report| (report.kind, report.label))
        .collect()
}

fn pair(kind: &str, label: &str) -> (String, String) {
    (kind.into(), label.into())
}

/// A plain report adds itself before what its children report.
#[test]
fn a_report_comes_before_its_childrens() {
    let tile =
        vstack![0; Text::new("Pages"), Text::new("42")].describe(Description::new("tile", "Pages"));
    let kinds: Vec<String> = reported(tile).into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(kinds, ["tile", "text", "text"]);
}

/// A whole report stands for its view: its children's are left out, and
/// a neighbour after it reports again.
#[test]
fn a_whole_report_leaves_out_its_childrens_and_only_theirs() {
    let tile = vstack![0; Text::new("Pages"), Text::new("42")]
        .describe(Description::new("tile", "Pages").whole());
    let after = Text::new("after");
    let kinds = reported(vstack![0; tile, after]);
    assert_eq!(kinds[0], pair("tile", "Pages"));
    assert_eq!(kinds.len(), 2, "{kinds:?}");
    assert_eq!(kinds[1].1, "after");
}

/// The index of the stop inside that holds the focus, or -1 while none
/// does, whichever stop of the screen's the focus is on.
#[test]
fn a_focused_index_counts_the_stops_inside() {
    let focused = |focus: usize| {
        testing::install();
        testing::reset();
        let row = hstack![0; Text::new("x").on_tap(0u8), Text::new("a").on_tap(1), Text::new("b").on_tap(2)]
            .describe(Description::new("tabs", "").focused_index());
        let mut node = testing::lower(vstack![0; Text::new("before").on_tap(9u8), row]);
        node.measure(Size::new(200, 200));
        node.interactions(Point::ORIGIN, &mut crate::view::Interactions::new(focus));
        node.render(Point::ORIGIN);
        let tabs = testing::descriptions()
            .into_iter()
            .find(|report| report.kind == "tabs")
            .unwrap();
        tabs.props.last().unwrap().1.clone()
    };
    assert_eq!(focused(0), "-1", "on the stop before the row");
    assert_eq!(focused(1), "0");
    assert_eq!(focused(3), "2");
    assert_eq!(focused(4), "-1", "past the row");
}

/// No report at all: neither the view's own nor its children's.
#[test]
fn report_none_reports_nothing_from_inside() {
    let rule = vstack![0; Text::new("hidden")].describe(Description::none());
    assert_eq!(reported(rule), []);
}

/// The states a view's report sends: its own first, in order, then a value
/// control's value, range and state, then the focus.
fn props(report: Description) -> Vec<(String, String)> {
    testing::install();
    testing::reset();
    let mut node = testing::lower::<()>(Text::new("x").describe(report));
    node.measure(Size::new(200, 200));
    node.render(Point::ORIGIN);
    testing::descriptions().remove(0).props
}

/// Each state as it was given, a value control's after them.
#[test]
fn a_reports_states_come_in_order_a_value_controls_last() {
    let report = Description::new("slider", "Size")
        .value(3, 9)
        .state("unit", "pt")
        .control_state()
        .focus();
    let props = props(report);
    let sent: Vec<(&str, &str)> = props
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    assert_eq!(
        sent,
        [
            ("unit", "pt"),
            ("value", "3"),
            ("max", "9"),
            ("state", "idle"),
            ("focused", "no")
        ]
    );
}

/// A label or value of a `\0` of its own is not cut there.
#[test]
fn a_nul_in_a_label_or_value_is_sent_as_a_space() {
    let report = Description::new("badge", "a\0b").state("note", "c\0d");
    assert_eq!(props(report), [(String::from("note"), String::from("c d"))]);
    let label = reported(Text::new("x").describe(Description::new("badge", "a\0b")));
    assert_eq!(label[0], pair("badge", "a b"));
}

/// A reported view of a test build costs four words more than the view, the
/// same on the stack or the heap, its report's text kept off the heap: the
/// test build runs in the room the shipped one is sized for.
#[test]
fn a_described_view_is_its_view_and_a_few_words() {
    use core::mem::{align_of, size_of};
    type Shown = crate::widgets::Rectangle;
    let words = 2 * size_of::<usize>() + size_of::<i32>() + size_of::<u32>();
    let most = (size_of::<Shown>() + words).next_multiple_of(align_of::<usize>());
    assert!(
        size_of::<super::Described<Shown>>() <= most,
        "{} bytes",
        size_of::<super::Described<Shown>>() - size_of::<Shown>()
    );
}

/// The report `view` draws first: its kind, label and states.
fn first(view: impl View<()>) -> testing::Described {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(Size::new(200, 2000));
    node.render(Point::ORIGIN);
    testing::descriptions().remove(0)
}

/// A report's words take no heap: a column of reported rows allocates what
/// the same column unreported does, a box a row, and no more.
#[test]
fn a_reported_row_allocates_what_an_unreported_one_does() {
    use crate::layout::VStack;
    use crate::testing::allocations::allocations;
    testing::install();
    let label = "OPDS Test Catalog";
    let plain = allocations(|| {
        let rows = (0..20).map(|_| Text::new(label));
        drop(testing::lower::<()>(VStack::with_room(0, 1).extend(rows)));
    });
    let reported = allocations(|| {
        let rows = (0..20).map(|_| {
            let report = Description::new("button", label).state("style", "plain");
            Text::new(label).describe(report.focus())
        });
        drop(testing::lower::<()>(VStack::with_room(0, 1).extend(rows)));
    });
    assert_eq!(reported, plain, "a report allocated");
}

/// Words too long for the pool, or past its room, are kept on the heap, and
/// read as they were given.
#[test]
fn words_past_the_pool_read_as_given() {
    use crate::layout::VStack;
    let long = "a".repeat(300);
    let report =
        first(Text::new("x").describe(Description::new("badge", &long).state("note", &long)));
    assert_eq!(
        (report.label, report.props),
        (long.clone(), vec![("note".into(), long)])
    );
    // Eighty reports alive at once, more than the pool holds.
    let labels: Vec<String> = (0..80)
        .map(|row| format!("row {row} {}", "b".repeat(60)))
        .collect();
    let rows = labels
        .iter()
        .map(|label| Text::new("x").describe(Description::new("row", label)));
    let shown: Vec<String> = reported(VStack::with_room(0, 1).extend(rows))
        .into_iter()
        .filter(|(kind, _)| kind == "row")
        .map(|(_, label)| label)
        .collect();
    assert_eq!(shown, labels);
}

/// A report given a state after a later report took the pool's top reads as
/// given, as does the later one; with neither held, the pool starts over.
#[test]
fn reports_built_side_by_side_keep_their_words() {
    let top = || super::words::with(|pool| pool.top());
    let earlier = Description::new("button", "One");
    let later = Description::new("button", "Two").state("style", "icon");
    let earlier = earlier.state("style", "plain");
    assert!(top() > 0, "the words are in the pool");
    let one = first(Text::new("x").describe(earlier));
    assert_eq!(
        (one.label.as_str(), one.props),
        ("One", vec![pair("style", "plain")])
    );
    let two = first(Text::new("x").describe(later));
    assert_eq!(
        (two.label.as_str(), two.props),
        ("Two", vec![pair("style", "icon")])
    );
    assert_eq!(top(), 0, "the pool starts over");
}
