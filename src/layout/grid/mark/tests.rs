//! A grid's cursor marked in the style in force, and never near a rule.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::super::Grid;
use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::Ink;
use crate::layout::{Modifiers, SelectionStyle};
use crate::testing::{self, DrawOp};
use crate::view::Node;
use crate::widgets::Rectangle;

/// Every shape drawn: the cells and the mark.
fn fills() -> Vec<Rect> {
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Shape { rect, .. } => Some(rect),
            _ => None,
        })
        .collect()
}

/// The rects a mark drew: an outline, or a grey or light-grey fill.
fn marks() -> Vec<Rect> {
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Shape {
                rect,
                stroke: Some(_),
                ..
            }
            | DrawOp::Shape {
                rect,
                ink: Ink::Grey | Ink::LightGrey,
                ..
            } => Some(rect),
            _ => None,
        })
        .collect()
}

/// The rules a grid drew.
fn rules() -> Vec<Rect> {
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Rect { rect, .. } => Some(rect),
            _ => None,
        })
        .collect()
}

/// Paints `grid` in a 200×92 room, `style` in force when one is given.
fn painted(grid: Grid<(), Rectangle>, style: Option<SelectionStyle>) {
    testing::reset();
    let mut view: Box<dyn Node<()>> = match style {
        Some(style) => Box::new(grid.selection_style(style)),
        None => Box::new(grid),
    };
    view.measure(Size::new(200, 92));
    view.render(Point::ORIGIN);
}

fn three_by_three() -> Grid<'static, (), Rectangle> {
    Grid::new(3, 9, |_| Rectangle::new())
        .square()
        .spacing(2, 2)
        .selection(Some(4))
}

#[test]
fn a_grid_marks_its_selection_only_when_asked() {
    testing::install();
    painted(three_by_three(), Some(SelectionStyle::ring()));
    assert!(marks().is_empty(), "a selection alone draws no mark");

    // Unruled, 2 px apart: the ring reaches half the gap, not its 7 px.
    painted(
        three_by_three().mark_selection(),
        Some(SelectionStyle::ring()),
    );
    assert_eq!(
        marks(),
        [Rect::new(84, 30, 31, 31)],
        "cell 4 is (85,31 29x29)"
    );

    // With no style set, the highlight: grey over the cell alone.
    painted(three_by_three().mark_selection(), None);
    assert_eq!(marks(), [Rect::new(85, 31, 29, 29)]);
}

#[test]
fn a_grid_marks_its_selection_in_the_style_in_force() {
    testing::install();
    // A fill goes behind the cell's view: before every cell, as cells never
    // overlap.
    let grey = SelectionStyle::filled(Ink::Grey);
    painted(three_by_three().mark_selection(), Some(grey));
    let shapes = fills();
    assert_eq!(shapes.len(), 10);
    assert_eq!(shapes[0], shapes[5], "the band, then cell 4 over it");
    assert!(matches!(
        testing::ops_log().first(),
        Some(DrawOp::Shape { ink: Ink::Grey, .. })
    ));

    // The app's style, with nothing round the grid.
    testing::reset();
    crate::layout::set_theme_style(grey);
    let mut grid = three_by_three().mark_selection();
    grid.measure(Size::new(200, 92));
    grid.render(Point::ORIGIN);
    assert!(matches!(
        testing::ops_log().first(),
        Some(DrawOp::Shape { ink: Ink::Grey, .. })
    ));
}

#[test]
fn a_ruled_grid_keeps_its_mark_inside_the_cell() {
    testing::install();
    let ruled = || three_by_three().grid_lines(1, 3, 2).mark_selection();
    let mut plain = ruled();
    plain.measure(Size::new(200, 92));
    let (_, at) = plain.cells.cell_at(plain.cells.board(Point::ORIGIN), 4);
    let size = plain.cells.cell_size;
    painted(ruled(), None);
    // The rule before the cell meets it, the one after is a pixel off it:
    // the mark keeps 2 pixels from each.
    let inside = Rect::new(at.x + 2, at.y + 2, size.width - 3, size.height - 3);
    assert_eq!(marks(), [inside]);
}

/// Whether `mark` keeps 2 pixels clear of `rule`.
fn clear_of(mark: Rect, rule: Rect) -> bool {
    let grown = Rect::new(
        mark.x() - 2,
        mark.y() - 2,
        mark.width() + 4,
        mark.height() + 4,
    );
    grown.right() <= rule.x()
        || rule.right() <= grown.x()
        || grown.bottom() <= rule.y()
        || rule.bottom() <= grown.y()
}

/// Nothing touches a separator, whatever the gap and the rules' widths: a
/// ring and a fill at the most a style asks, on corner, edge and middle cells.
#[test]
fn a_grid_mark_never_comes_within_2_px_of_a_rule() {
    testing::install();
    let styles = [
        SelectionStyle::ring(),
        SelectionStyle::filled(Ink::Grey).offset(Insets::all(7)),
    ];
    for gap in 0..=6 {
        for minor in 1..=3 {
            for major in 1..=5 {
                for cell in [0, 4, 8, 10, 13, 17] {
                    for style in styles {
                        let grid = Grid::new(6, 18, |_| Rectangle::new())
                            .spacing(gap, gap)
                            .aspect(1, 1)
                            .grid_lines(minor, 3, major)
                            .selection(Some(cell))
                            .mark_selection();
                        painted(grid, Some(style));
                        let (marks, rules) = (marks(), rules());
                        assert_eq!(marks.len(), 1);
                        for rule in &rules {
                            assert!(
                                clear_of(marks[0], *rule),
                                "gap {gap}, minor {minor}, major {major}, cell {cell}, \
                                 {style:?}: mark {:?} by rule {rule:?}",
                                marks[0]
                            );
                        }
                    }
                }
            }
        }
    }
}
