//! A board of square cells: one view, one interaction, however many cells.

use alloc::boxed::Box;

use crate::geometry::{Point, Rect, Size};
use crate::view::{InputMask, Interactions, Trigger, View};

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
/// # use xpui::{CellGrid, Renderer};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Press(usize) }
/// # xpui::testing::install();
/// # let lit = [false; 25];
/// CellGrid::new(5, 5, move |index, cell| Renderer::fill_rect(cell, lit[index]))
///     .on_cell_tap(Msg::Press);
/// ```
pub struct CellGrid<M> {
    columns: usize,
    rows: usize,
    paint: Box<dyn Fn(usize, Rect)>,
    tap: Option<fn(usize) -> M>,
    cell: i32,
    width: i32,
}

impl<M> CellGrid<M> {
    /// A board whose cells `paint` draws, given each one's index and
    /// rectangle. A count of zero is taken as one.
    pub fn new(columns: usize, rows: usize, paint: impl Fn(usize, Rect) + 'static) -> Self {
        CellGrid {
            columns: columns.max(1),
            rows: rows.max(1),
            paint: Box::new(paint),
            tap: None,
            cell: 0,
            width: 0,
        }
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

impl<M: 'static> View<M> for CellGrid<M> {
    fn measure(&mut self, available: Size) {
        self.cell = (available.width / self.columns as i32)
            .min(available.height / self.rows as i32)
            .max(1);
        self.width = available.width;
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
            (self.paint)(index, cell);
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
