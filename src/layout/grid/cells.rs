//! Where a grid's cells go: its layout, free of the message and the cell's
//! view, so every grid in an app shares one copy of its code.

use alloc::boxed::Box;

use super::{Build, GridCell, Height, Lines, adaptive_columns};
use crate::geometry::{Point, Rect, Size};
use crate::host::Renderer;
use crate::view::{InputMask, Interactions, Trigger};

/// A grid's layout: everything but its views and its message.
pub(super) struct Cells {
    pub(super) columns: usize,
    pub(super) adaptive: Option<i32>,
    pub(super) count: usize,
    pub(super) spacing: (i32, i32),
    pub(super) height: Height,
    pub(super) selection: Option<usize>,
    pub(super) lines: Option<Lines>,
    /// Laid out: columns in use, a cell's size, and the grid's width.
    pub(super) used: usize,
    pub(super) cell_size: Size,
    pub(super) width: i32,
}

impl Cells {
    pub(super) fn rows(&self) -> usize {
        self.count.div_ceil(self.used)
    }

    /// How wide the outside rules are: the room kept round the cells.
    pub(super) fn outer(&self) -> i32 {
        self.lines.map_or(0, |lines| lines.major)
    }

    /// The cells' own rectangle, for the grid laid out at `origin`, inside
    /// the outside rules.
    pub(super) fn board(&self, origin: Point) -> Rect {
        let (horizontal, vertical) = self.spacing;
        let (columns, rows) = (self.used as i32, self.rows() as i32);
        let width = columns * self.cell_size.width + (columns - 1).max(0) * horizontal;
        let height = rows * self.cell_size.height + (rows - 1).max(0) * vertical;
        let outer = self.outer();
        let x = origin.x + (self.width - width) / 2;
        Rect::new(x, origin.y + outer, width, height)
    }

    /// Draws the grid at `origin`: `build` builds, draws and drops each cell
    /// in turn, then the rules.
    pub(super) fn draw(&self, origin: Point, build: &dyn Build) {
        let board = self.board(origin);
        for index in 0..self.count {
            let (cell, at) = self.cell_at(board, index);
            build.cell(cell, self.cell_size, Some(at));
        }
        if let Some(lines) = self.lines {
            (lines.draw)(self, lines, board);
        }
    }

    /// Draws `lines` round and between the cells of `board`.
    pub(super) fn draw_rules(&self, lines: Lines, board: Rect) {
        // The rules run the length of the board and its outside rules.
        let (cell, (horizontal, vertical), outer) = (self.cell_size, self.spacing, lines.major);
        let (wide, tall) = (board.width() + 2 * outer, board.height() + 2 * outer);
        let (columns, rows) = (self.used, self.rows());
        for boundary in 0..=columns {
            let width = lines.width(boundary, columns);
            if width > 0 {
                let x = Lines::offset(boundary, columns, cell.width, horizontal, width);
                let rule = Rect::new(board.x() + x, board.y() - outer, width, tall);
                Renderer::fill_rect(rule, true);
            }
        }
        for boundary in 0..=rows {
            let width = lines.width(boundary, rows);
            if width > 0 {
                let y = Lines::offset(boundary, rows, cell.height, vertical, width);
                let rule = Rect::new(board.x() - outer, board.y() + y, wide, width);
                Renderer::fill_rect(rule, true);
            }
        }
    }

    pub(super) fn cell_at(&self, board: Rect, index: usize) -> (GridCell, Point) {
        let (row, column) = (index / self.used, index % self.used);
        let at = Point::new(
            board.x() + column as i32 * (self.cell_size.width + self.spacing.0),
            board.y() + row as i32 * (self.cell_size.height + self.spacing.1),
        );
        let cell = GridCell {
            index,
            row,
            column,
            selected: self.selection == Some(index),
        };
        (cell, at)
    }

    /// Lays the cells out in `available`; `build` measures the first cell,
    /// for a grid as tall as it.
    pub(super) fn measure(&mut self, available: Size, build: &dyn Build) {
        let (horizontal, vertical) = self.spacing;
        self.width = available.width.max(0);
        self.used = match self.adaptive {
            Some(min) => adaptive_columns(self.width, min, horizontal),
            // A short row keeps the cells' width: two covers on a four-wide
            // shelf are two quarter-width cells, not two halves.
            None => self.columns.max(1),
        };
        let (columns, outer) = (self.used as i32, 2 * self.outer());
        let mut width = ((self.width - outer - horizontal * (columns - 1)) / columns).max(0);
        let height = match self.height {
            Height::Square => {
                let rows = self.rows().max(1) as i32;
                let tall = available.height - outer - vertical * (rows - 1);
                width = width.min((tall / rows).max(0));
                width
            }
            Height::Aspect(ratio_width, ratio_height) => width * ratio_height / ratio_width,
            Height::Content if self.count > 0 => build.cell(
                self.cell_at(Rect::new(0, 0, 0, 0), 0).0,
                Size::new(width, available.height),
                None,
            ),
            Height::Content => 0,
        };
        self.cell_size = Size::new(width, height);
    }

    pub(super) fn size(&self) -> Size {
        let board = self.board(Point::ORIGIN);
        Size::new(self.width, board.height() + 2 * self.outer())
    }

    /// One region for the full rows of the board, resolved to a cell from
    /// where the tap landed, and one for a partial last row as wide as its
    /// cells, so a tap on an empty slot is a tap on nothing. A tap in a gap
    /// goes to the cell above and to the left of it.
    pub(super) fn interactions<M: 'static>(
        &self,
        origin: Point,
        make: fn(usize) -> M,
        out: &mut Interactions<M>,
    ) {
        let (columns, count) = (self.used, self.count);
        if columns == 0 || count == 0 {
            return;
        }
        let pitch = Size::new(
            (self.cell_size.width + self.spacing.0).max(1),
            (self.cell_size.height + self.spacing.1).max(1),
        );
        let board = self.board(origin);
        let (full, rest) = (count / columns, count % columns);
        // Cells `first..` laid out `wide` across and `tall` down from the
        // region's corner.
        let region = |first: usize, wide: usize, tall: usize| {
            move |at: Point| {
                let column = (at.x / pitch.width).clamp(0, wide as i32 - 1) as usize;
                let row = (at.y / pitch.height).clamp(0, tall as i32 - 1) as usize;
                make(first + row * columns + column)
            }
        };
        if full > 0 {
            let height = if rest == 0 {
                board.height()
            } else {
                full as i32 * pitch.height
            };
            let rect = Rect::new(board.x(), board.y(), board.width(), height);
            out.declare(
                rect,
                InputMask::TAP,
                Trigger::Located(Box::new(region(0, columns, full))),
            );
        }
        if rest > 0 {
            let width = rest as i32 * pitch.width - self.spacing.0;
            let y = board.y() + full as i32 * pitch.height;
            let rect = Rect::new(board.x(), y, width, self.cell_size.height);
            let located = region(full * columns, rest, 1);
            out.declare(rect, InputMask::TAP, Trigger::Located(Box::new(located)));
        }
    }
}
