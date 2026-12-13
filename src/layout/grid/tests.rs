//! How a grid lays out, draws lazily, resolves taps and moves a cursor.

use super::*;
use crate::testing::{self, DrawOp};
use crate::{Ink, Rect, Rectangle, Text};

fn fills() -> Vec<Rect> {
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Shape { rect, .. } => Some(rect),
            _ => None,
        })
        .collect()
}

#[test]
fn a_square_grid_fits_both_axes_and_centres_itself() {
    testing::install();
    testing::reset();
    let mut grid: Grid<(), _> = Grid::new(3, 9, |_| Rectangle::new()).square().spacing(2, 2);
    grid.measure(Size::new(200, 92));
    // Height limits it: (92 - 4) / 3 = 29 a cell; 3*29 + 4 = 91 wide.
    assert_eq!(grid.size(), Size::new(200, 91));
    grid.render(Point::ORIGIN);
    let cells = fills();
    assert_eq!(cells.len(), 9, "every cell built and drawn");
    assert_eq!(cells[0], Rect::new(54, 0, 29, 29));
    assert_eq!(cells[4], Rect::new(85, 31, 29, 29), "row 1, column 1");
}

#[test]
fn a_cell_is_as_tall_as_its_content_unless_told_otherwise() {
    testing::install();
    let mut grid: Grid<(), _> = Grid::new(2, 4, |cell| Text::new(crate::join!(cell.index)));
    grid.measure(Size::new(100, 500));
    assert_eq!(grid.size(), Size::new(100, 2 * 17));
    let mut grid: Grid<(), _> = Grid::new(2, 4, |_| Rectangle::new()).aspect(2, 1);
    grid.measure(Size::new(100, 500));
    assert_eq!(grid.size(), Size::new(100, 2 * 25));
}

#[test]
fn adaptive_columns_fit_as_many_as_the_width_allows() {
    testing::install();
    let mut grid: Grid<(), _> = Grid::new(1, 10, |_| Rectangle::new())
        .columns(Columns::adaptive(30))
        .spacing(10, 0)
        .aspect(1, 1);
    grid.measure(Size::new(150, 500));
    // (150 + 10) / 40 = 4 columns of (150 - 30) / 4 = 30; 3 rows.
    assert_eq!(grid.size().height, 3 * 30);
}

/// A count replaces the one `new` was given, and the adaptive width before
/// it; zero is one column.
#[test]
fn a_column_count_replaces_new_s_and_an_adaptive_one() {
    testing::install();
    let laid = |columns: Columns| {
        let mut grid: Grid<(), _> = Grid::new(1, 12, |_| Rectangle::new())
            .columns(Columns::adaptive(30))
            .columns(columns)
            .spacing(10, 0)
            .aspect(1, 1);
        grid.measure(Size::new(150, 5000));
        grid.cells.used
    };
    assert_eq!(laid(Columns::count(3)), 3);
    assert_eq!(laid(Columns::count(0)), 1);
    assert_eq!(laid(Columns::adaptive(30)), 4);
}

#[test]
fn a_screen_learns_the_adaptive_column_count_the_grid_draws() {
    testing::install();
    for width in [0, 29, 30, 69, 70, 150, 480, 1072] {
        let columns = adaptive_columns(width, 30, 10);
        let mut grid: Grid<(), _> = Grid::new(1, 12, |_| Rectangle::new())
            .columns(Columns::adaptive(30))
            .spacing(10, 0)
            .aspect(1, 1);
        grid.measure(Size::new(width, 5000));
        assert_eq!(grid.cells.used, columns, "at {width} px");
    }
    assert_eq!(adaptive_columns(150, 30, 10), 4);
    assert_eq!(adaptive_columns(10, 30, 10), 1, "at least one");
    assert_eq!(
        adaptive_columns(100, 0, -5),
        100,
        "a nonsense minimum is one pixel"
    );
}

#[test]
fn the_closure_sees_the_selection() {
    testing::install();
    testing::reset();
    let mut grid: Grid<(), _> = Grid::new(2, 4, |cell| {
        Rectangle::new().fill(if cell.selected {
            Ink::Black
        } else {
            Ink::White
        })
    })
    .aspect(1, 1)
    .selection(Some(2));
    grid.measure(Size::new(40, 100));
    grid.render(Point::ORIGIN);
    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert!(lines[2].ends_with("rect fill"), "{lines:?}");
    assert!(lines[0].ends_with("white") && lines[3].ends_with("white"));
}

#[test]
fn one_region_resolves_a_tap_to_its_cell() {
    testing::install();
    let mut grid: Grid<usize, _> = Grid::new(3, 9, |_| Rectangle::new())
        .square()
        .spacing(2, 2)
        .on_cell_tap(|index| index);
    grid.measure(Size::new(92, 92));
    let mut out = Interactions::new(0);
    grid.interactions(Point::new(10, 10), &mut out);
    assert_eq!(out.items().len(), 1, "one region for nine cells");
    let item = &out.items()[0];
    assert_eq!(item.rect, Rect::new(10, 10, 91, 91));
    let at = |x, y| {
        item.trigger
            .resolve_at(item.rect, Point::new(10 + x, 10 + y))
            .unwrap()
    };
    assert_eq!(at(0, 0), 0);
    assert_eq!(at(45, 45), 4);
    assert_eq!(at(90, 90), 8);
    assert_eq!(at(30, 0), 0, "a tap in a gap goes to the cell before it");
    assert_eq!(at(31, 0), 1);
}

#[test]
fn rules_are_major_outside_and_every_third_cell() {
    testing::install();
    testing::reset();
    let mut grid: Grid<(), _> = Grid::new(5, 25, |_| crate::Spacer::new())
        .square()
        .grid_lines(1, 3, 3);
    grid.measure(Size::new(50, 50));
    grid.render(Point::ORIGIN);
    let widths: Vec<i32> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Rect { rect, .. } if rect.height() > rect.width() => Some(rect.width()),
            _ => None,
        })
        .collect();
    assert_eq!(widths, [3, 1, 1, 3, 1, 3], "the right edge is major too");
}

#[test]
fn rules_take_room_of_their_own_and_cover_no_cell() {
    testing::install();
    testing::reset();
    // Three 16 px cells 3 px apart, inside 3 px outside rules: 60 px.
    let mut grid: Grid<usize, _> = Grid::new(3, 9, |_| Rectangle::new())
        .square()
        .spacing(3, 3)
        .grid_lines(1, 3, 3)
        .on_cell_tap(|index| index);
    grid.measure(Size::new(60, 60));
    assert_eq!(grid.cells.cell_size, Size::new(16, 16));
    assert_eq!(Node::<usize>::size(&grid), Size::new(60, 60));
    grid.render(Point::ORIGIN);
    let cells = fills();
    let rules: Vec<Rect> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Rect { rect, .. } => Some(rect),
            _ => None,
        })
        .collect();
    assert_eq!(cells.len(), 9);
    assert_eq!(cells[0], Rect::new(3, 3, 16, 16), "inside the outside rule");
    assert_eq!(rules.len(), 8);
    assert!(rules.contains(&Rect::new(0, 0, 3, 60)), "{rules:?}");
    assert!(rules.contains(&Rect::new(57, 0, 3, 60)), "{rules:?}");
    assert!(rules.contains(&Rect::new(20, 0, 1, 60)), "{rules:?}");
    for rule in &rules {
        for cell in &cells {
            assert!(!rule.intersects(*cell), "{rule:?} covers {cell:?}");
        }
    }
    let mut out = Interactions::new(usize::MAX);
    grid.interactions(Point::ORIGIN, &mut out);
    assert_eq!(
        out.items()[0].rect,
        Rect::new(3, 3, 54, 54),
        "taps on the cells"
    );
}

#[test]
fn step_moves_by_a_row_with_four_keys_and_by_one_with_two() {
    testing::install();
    testing::set_has_left_right_keys(true);
    assert_eq!(step(4, 9, 3, Key::Down), 7);
    assert_eq!(step(1, 9, 3, Key::Up), 7, "wraps");
    assert_eq!(step(8, 9, 3, Key::Right), 0);
    assert_eq!(step(4, 9, 3, Key::Confirm), 4);
    testing::set_has_left_right_keys(false);
    assert_eq!(step(4, 9, 3, Key::Down), 5);
    assert_eq!(step(0, 9, 3, Key::Up), 8);
    assert_eq!(step(3, 0, 3, Key::Down), 0, "no cells");
}

#[test]
fn a_partial_last_row_keeps_the_column_and_its_empty_slots_take_no_taps() {
    testing::install();
    testing::set_has_left_right_keys(true);
    // Ten cells three wide: the last row is cell 9 alone, in column 0.
    assert_eq!(
        step(0, 10, 3, Key::Up),
        9,
        "up from the top wraps to the same column"
    );
    assert_eq!(
        step(1, 10, 3, Key::Up),
        7,
        "column 1 has no last cell: skip that row"
    );
    assert_eq!(
        step(8, 10, 3, Key::Down),
        2,
        "down past the end wraps to the top"
    );
    assert_eq!(step(6, 10, 3, Key::Down), 9);
    assert_eq!(step(9, 10, 3, Key::Down), 0);
    testing::set_has_left_right_keys(false);

    let mut grid: Grid<usize, _> = Grid::new(3, 7, |_| Rectangle::new())
        .square()
        .on_cell_tap(|index| index);
    grid.measure(Size::new(90, 90));
    let mut out = Interactions::new(usize::MAX);
    grid.interactions(Point::ORIGIN, &mut out);
    let hit = |x: i32, y: i32| {
        let at = Point::new(x, y);
        out.items()
            .iter()
            .find(|item| item.rect.contains(at))
            .and_then(|item| item.trigger.resolve_at(item.rect, at))
    };
    assert_eq!(hit(15, 15), Some(0));
    assert_eq!(hit(75, 45), Some(5));
    assert_eq!(hit(15, 75), Some(6), "the last row's one cell");
    assert_eq!(hit(45, 75), None, "an empty slot is not the last cell");
    assert_eq!(hit(75, 75), None);
}

#[test]
fn fewer_cells_than_columns_keep_the_cells_width() {
    testing::install();
    let mut grid: Grid<(), _> = Grid::new(4, 2, |_| Rectangle::new()).spacing(0, 0);
    grid.measure(Size::new(400, 100));
    assert_eq!(
        grid.cells.cell_size.width, 100,
        "a quarter of the row, as with four"
    );
}

/// A cell whose view asks for a tap of its own is found by a test: the grid
/// draws and drops it, so the tap would never be declared.
#[test]
#[should_panic(expected = "asks for a tap of its own")]
fn a_cell_that_asks_for_its_own_tap_is_found_by_a_test() {
    use crate::Modifiers;
    testing::install();
    let mut grid: Grid<'_, u8, _> = Grid::new(2, 4, |_| Rectangle::new().on_tap(7u8));
    grid.measure(Size::new(200, 200));
    grid.render(Point::ORIGIN);
}

/// The closure may borrow what it shows, as a body does.
#[test]
fn a_cells_closure_borrows_its_model() {
    testing::install();
    let titles = [String::from("Emma"), String::from("Dune")];
    let mut grid: Grid<'_, (), _> = Grid::new(2, titles.len(), |cell| {
        Text::new(titles[cell.index].as_str())
    });
    grid.measure(Size::new(200, 200));
    assert!(grid.size().height > 0);
}

#[test]
fn an_empty_grid_takes_no_room_draws_nothing_and_keeps_the_cursor_at_zero() {
    testing::install();
    testing::reset();
    let mut grid: Grid<usize, _> = Grid::new(3, 0, |_| Rectangle::new()).on_cell_tap(|index| index);
    grid.measure(Size::new(200, 200));
    assert_eq!(grid.size().height, 0, "no row to give height to");
    grid.render(Point::ORIGIN);
    assert!(fills().is_empty(), "no cell built");
    let mut out = Interactions::new(0);
    grid.interactions(Point::ORIGIN, &mut out);
    assert!(out.items().is_empty(), "nothing to tap");
    for key in [Key::Up, Key::Down, Key::Left, Key::Right] {
        assert_eq!(step(0, 0, 3, key), 0);
    }
}
