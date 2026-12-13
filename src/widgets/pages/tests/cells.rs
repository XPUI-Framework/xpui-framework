//! A bar's cells: composed again on every pass, and in the focus order or
//! not as the board has keys.

use super::{ICON, declared, drawn, messages};
use crate::geometry::{Point, Size};
use crate::testing;
use crate::view::{InputMask, Interactions, Node};
use crate::widgets::TabBar;

/// A bar keeps its labels, not its cells: lowering one of five tabs puts no
/// more on the heap than lowering one of two.
#[test]
fn a_tab_bar_keeps_its_labels_not_its_cells() {
    use crate::testing::allocations::allocations;
    use crate::widgets::{Image, Label};
    testing::install();
    let lowered = |count: usize| {
        let labels = (0..count).map(|_| Label::image(Image::new(&ICON, 24, 24), "Tab"));
        let bar = TabBar::new(labels.collect::<Vec<_>>(), Some(0)).on_select(|index| index);
        allocations(|| drop(testing::lower(bar)))
    };
    assert_eq!(lowered(5), lowered(2));
}

/// Each cell is composed again to be drawn, and finds the focus where the
/// bar's walk did: the focused tab, the second, is the one ringed, under
/// the ring, and highlighted with no style set.
#[test]
fn a_tab_bar_rings_the_focused_cell_it_composed_again() {
    testing::install();
    testing::reset();
    let lines = focused_second();
    let marks: Vec<&String> = lines
        .iter()
        .filter(|line| line.ends_with("rounded=4 fill light-grey"))
        .collect();
    assert_eq!(marks.len(), 1, "{lines:?}");
    // The second of three 96-px cells, its own width, 5 in at the top.
    assert_eq!(
        *marks[0],
        "shape       (102,5 94x54) rounded=4 fill light-grey"
    );
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );

    testing::reset();
    crate::layout::set_theme_style(crate::layout::SelectionStyle::ring());
    let lines = focused_second();
    let rings: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains("stroke"))
        .collect();
    assert_eq!(rings.len(), 1, "{lines:?}");
    // The second of three 96-px cells, 7 px of reach at its sides, 5 in at
    // the top and none below.
    assert_eq!(*rings[0], "shape       (95,5 108x54) rounded=11 stroke=3");
}

/// The draw log of a bar of three tabs, the second focused.
fn focused_second() -> Vec<String> {
    use crate::widgets::{Image, Label};
    let tabs = [0, 1, 2].map(|_| Label::image(Image::new(&ICON, 24, 24), "Tab"));
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index));
    Node::<usize>::measure(&mut bar, Size::new(300, 400));
    let mut out = Interactions::new(1);
    bar.interactions(Point::ORIGIN, &mut out);
    bar.render(Point::ORIGIN);
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

/// The selected tab, focused, in a bar at the panel's foot, under the
/// ring: its ring keeps 2 px clear of the mark over it and of its icon, and
/// stays inside the bar, so it never reaches the edge below.
#[test]
fn a_selected_tabs_ring_clears_its_mark_its_icon_and_the_bars_foot() {
    use crate::widgets::{Image, Label};
    testing::install();
    testing::reset();
    crate::layout::set_theme_style(crate::layout::SelectionStyle::ring());
    let tabs = [0, 1].map(|_| Label::image(Image::new(&ICON, 24, 24), "Tab"));
    let mut bar = testing::lower(TabBar::new(tabs, Some(0)).on_select(|index| index));
    Node::<usize>::measure(&mut bar, Size::new(300, 400));
    let height = Node::<usize>::size(&bar).height;
    bar.interactions(Point::ORIGIN, &mut Interactions::new(0));
    bar.render(Point::ORIGIN);
    let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    // The rect of the first op that `is`, from its first four numbers.
    let rect = |is: &dyn Fn(&str) -> bool| {
        let line = lines.iter().find(|line| is(line));
        let line = line.unwrap_or_else(|| panic!("not in {lines:?}"));
        let numbers: Vec<i32> = line
            .split(|letter: char| !letter.is_ascii_digit() && letter != '-')
            .filter_map(|number| number.parse().ok())
            .collect();
        crate::geometry::Rect::new(numbers[0], numbers[1], numbers[2], numbers[3])
    };
    let mark = rect(&|line| line.ends_with("rect fill"));
    let ring = rect(&|line| line.ends_with("stroke=3"));
    let icon = rect(&|line| line.starts_with("image"));
    // The line is row 0 and the mark lies over it, 3 rows.
    assert_eq!((mark.y(), mark.height()), (0, 3), "{mark:?}");
    assert!(
        ring.y() >= mark.bottom() + 2,
        "ring {ring:?} on mark {mark:?}"
    );
    assert!(
        icon.y() >= ring.y() + 3 + 2,
        "ring {ring:?} on icon {icon:?}"
    );
    assert!(
        ring.bottom() <= height,
        "ring {ring:?} below the bar's {height}"
    );
}

/// An `on_touch` bar is an `on_select` one on every board: each cell a tap
/// target and a focus stop, ringed alike when it holds the focus, so a tap
/// selects a cell before it opens it on a touch-only board too.
#[test]
// The deprecated name, called on purpose: it must still be `on_select`.
#[allow(deprecated)]
fn a_tab_bar_on_touch_is_in_the_focus_order_on_every_board() {
    use crate::widgets::{Image, Label};
    for keys in [false, true] {
        testing::install();
        testing::reset();
        testing::set_has_keys(keys);
        let tabs = || {
            [
                Label::image(Image::new(&ICON, 24, 24), "Files"),
                Label::image(Image::new(&ICON, 24, 24), "Opds"),
            ]
        };
        let mut touched = testing::lower(TabBar::new(tabs(), None).on_touch(|index| index));
        let mut selected = testing::lower(TabBar::new(tabs(), None).on_select(|index| index));
        let mut marks = Vec::new();
        for bar in [&mut touched, &mut selected] {
            drawn::<usize>(bar, Size::new(300, 400));
            assert_eq!(messages(bar), [(0, 0), (154, 1)]);
            assert_eq!(
                declared(bar, InputMask::FOCUS),
                [(0, 0), (154, 1)],
                "every cell a stop, keys: {keys}"
            );
            let mut out = Interactions::new(1);
            Node::<usize>::interactions(bar, Point::new(0, 100), &mut out);
            assert_eq!(out.focusable_count(), 2);
            let lines = drawn::<usize>(bar, Size::new(300, 400));
            let mark: Vec<String> = lines
                .into_iter()
                .filter(|line| line.contains("fill light-grey"))
                .collect();
            assert!(!mark.is_empty(), "the focused cell is highlighted");
            marks.push(mark);
        }
        assert_eq!(marks[0], marks[1], "the same highlight as on_select's");
    }
}
