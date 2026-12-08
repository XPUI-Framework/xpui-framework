//! A board of square cells: one view, one interaction, however many cells.

use alloc::boxed::Box;

use crate::geometry::{Point, Rect, Size};
use crate::view::{Element, InputMask, Interactions, Node, Trigger};
use crate::widgets::Pen;

/// A board of `columns` × `rows` square cells, as large as the space it is
/// given allows and centred across it, each painted by a closure given its
/// index and rectangle.
///
/// For a puzzle, a game board, a calendar: many targets drawn alike. A cell
/// is not a view, so a board costs one closure however many cells it has, and
/// [`on_cell_tap`](CellGrid::on_cell_tap) declares one interaction for all of
/// them rather than one each. Cells count along rows from the top left.
///
/// The board is touch-only: there is no single focus for the keys to move
/// over, so the screen keeps its own cursor and draws it in `paint`.
///
/// ```rust
/// # use xpui::{CellGrid, Ink, Pen, Rect, Shape};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Press(usize) }
/// # xpui::testing::install();
/// # let lit = [false; 25];
/// let ink = |on: bool| if on { Ink::Black } else { Ink::White };
/// CellGrid::new(5, 5, move |pen: &Pen, index, cell: Rect| pen.fill(cell, Shape::Rect, ink(lit[index])))
///     .on_cell_tap(Msg::Press);
/// ```
pub struct CellGrid<M> {
    columns: usize,
    rows: usize,
    paint: Box<dyn Fn(&Pen, usize, Rect)>,
    tap: Option<fn(usize) -> M>,
    cell: i32,
    width: i32,
    hug: bool,
}

impl<M> CellGrid<M> {
    /// A board whose cells `paint` draws with the pen, given each one's
    /// index and rectangle. A count of zero is taken as one.
    pub fn new(columns: usize, rows: usize, paint: impl Fn(&Pen, usize, Rect) + 'static) -> Self {
        CellGrid {
            columns: columns.max(1),
            rows: rows.max(1),
            paint: Box::new(paint),
            tap: None,
            cell: 0,
            width: 0,
            hug: false,
        }
    }

    /// As wide as its cells, not as all it is offered: for a parent that
    /// places the board itself, such as
    /// [`padding_centred`](crate::Modifiers::padding_centred).
    pub fn hug(mut self) -> Self {
        self.hug = true;
        self
    }

    /// Sends `make(index)` for a tap on a cell.
    pub fn on_cell_tap(mut self, make: fn(usize) -> M) -> Self {
        self.tap = Some(make);
        self
    }

    /// The cells' rectangle, for the board laid out at `origin`.
    fn board(&self, origin: Point) -> Rect {
        let (width, height) = (
            self.columns as i32 * self.cell,
            self.rows as i32 * self.cell,
        );
        Rect::new(origin.x + (self.width - width) / 2, origin.y, width, height)
    }
}

#[cfg(not(feature = "engine"))]
impl<M: 'static> crate::view::engine::ANode<M> for CellGrid<M> {}
impl<M: 'static> Node<M> for CellGrid<M> {
    fn measure(&mut self, available: Size) {
        self.cell = (available.width / self.columns as i32)
            .min(available.height / self.rows as i32)
            .max(1);
        self.width = match self.hug {
            true => self.columns as i32 * self.cell,
            false => available.width,
        };
    }

    fn size(&self) -> Size {
        Size::new(self.width, self.rows as i32 * self.cell)
    }

    fn render(&self, origin: Point) {
        let board = self.board(origin);
        crate::describe!("grid", board, "",
            "columns" => crate::host::inspect::Num::new(self.columns as i32).as_str(),
            "rows" => crate::host::inspect::Num::new(self.rows as i32).as_str());
        for index in 0..self.columns * self.rows {
            let (row, column) = ((index / self.columns) as i32, (index % self.columns) as i32);
            let cell = Rect::new(
                board.x() + column * self.cell,
                board.y() + row * self.cell,
                self.cell,
                self.cell,
            );
            (self.paint)(&Pen::new(), index, cell);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let Some(make) = self.tap else {
            return;
        };
        let (columns, rows, cell) = (self.columns, self.rows, self.cell);
        let located = move |at: Point| {
            let column = (at.x / cell).clamp(0, columns as i32 - 1) as usize;
            let row = (at.y / cell).clamp(0, rows as i32 - 1) as usize;
            make(row * columns + column)
        };
        out.declare(
            self.board(origin),
            InputMask::TAP,
            Trigger::Located(Box::new(located)),
        );
    }
}

#[cfg(not(feature = "engine"))]
impl<M: 'static> crate::view::engine::AnElement<M> for CellGrid<M> {}
impl<M: 'static> Element<M> for CellGrid<M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Ink, Shape};
    use crate::testing;

    /// What a 3 × 2 board of filled cells draws, laid out in `available`.
    fn drawn(board: &mut CellGrid<u8>, available: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        board.measure(available);
        board.render(Point::ORIGIN);
        testing::ops_log().iter().map(|op| op.to_line()).collect()
    }

    #[test]
    fn a_hugging_board_is_as_wide_as_its_cells() {
        let cells = || {
            CellGrid::<u8>::new(3, 2, |pen: &Pen, _, cell| {
                pen.fill(cell, Shape::Rect, Ink::Black)
            })
        };
        // Centred across all it is offered, and as wide.
        let mut wide = cells();
        let lines = drawn(&mut wide, Size::new(300, 100));
        assert_eq!(wide.size(), Size::new(300, 100));
        assert!(lines[0].contains("(75,0 50x50)"), "{lines:?}");
        // Hugging: as wide as its cells, from its own left edge.
        let mut hugging = cells().hug();
        let lines = drawn(&mut hugging, Size::new(300, 100));
        assert_eq!(hugging.size(), Size::new(150, 100));
        assert!(lines[0].contains("(0,0 50x50)"), "{lines:?}");
    }
}
