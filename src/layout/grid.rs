//! A grid of cells built from one closure: a puzzle board, a calendar, a
//! shelf of covers.
//!
//! Cells are lazy. The closure builds a cell's view when the grid is drawn,
//! draws it, and drops it, so a board of 81 cells holds one cell at a time,
//! and taps reach the screen through one region for the whole board.

use alloc::boxed::Box;
use alloc::rc::Rc;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Button, Input, Renderer};
use crate::view::{InputMask, Interactions, Trigger, View};

/// What a grid's closure is told about the cell it builds.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GridCell {
    /// Its position, counting along rows from the top left.
    pub index: usize,
    /// Its row, from the top.
    pub row: usize,
    /// Its column, from the left.
    pub column: usize,
    /// Whether it is the grid's [`selection`](Grid::selection).
    pub selected: bool,
}

/// How tall a cell is against its width.
#[derive(Copy, Clone)]
enum Height {
    /// Square, and the grid shrinks its cells to fit the height it is offered.
    Square,
    /// `width * .1 / .0`.
    Aspect(i32, i32),
    /// As tall as the first cell's view asks.
    Content,
}

/// The rules a grid draws between its cells.
#[derive(Copy, Clone)]
struct Lines {
    minor: i32,
    every: usize,
    major: i32,
}

/// `count` cells in rows of `columns`, each a view the closure builds.
///
/// It takes the width it is offered and splits it between the columns, less
/// [`spacing`](Grid::spacing). A cell is as tall as the first cell's view
/// unless [`square`](Grid::square) or [`aspect`](Grid::aspect) says otherwise.
/// A square grid also fits the height it is offered, and centres itself.
///
/// Keys stay with the screen: it keeps a cursor, moves it with
/// [`grid::step`](crate::grid::step), and passes it to
/// [`selection`](Grid::selection), which the closure sees as
/// [`GridCell::selected`].
///
/// ```rust
/// # use xpui::{Grid, Ink, Rectangle};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Press(usize) }
/// # xpui::testing::install();
/// # let (lit, cursor) = ([false; 25], 0);
/// Grid::new(5, 25, move |cell| {
///     Rectangle::new().fill(if lit[cell.index] { Ink::Black } else { Ink::White })
/// })
/// .square()
/// .spacing(4, 4)
/// .selection(Some(cursor))
/// .on_cell_tap(Msg::Press);
/// ```
pub struct Grid<M, V> {
    columns: usize,
    adaptive: Option<i32>,
    count: usize,
    cell: Box<dyn Fn(GridCell) -> V>,
    spacing: (i32, i32),
    height: Height,
    selection: Option<usize>,
    tap: Option<Rc<dyn Fn(usize) -> M>>,
    lines: Option<Lines>,
    /// Laid out: columns in use, a cell's size, and the grid's width.
    used: usize,
    cell_size: Size,
    width: i32,
}

impl<M, V: View<M>> Grid<M, V> {
    /// `count` cells in rows of `columns`, each built by `cell`. A column
    /// count of zero is taken as one.
    pub fn new(columns: usize, count: usize, cell: impl Fn(GridCell) -> V + 'static) -> Self {
        Grid {
            columns: columns.max(1),
            adaptive: None,
            count,
            cell: Box::new(cell),
            spacing: (0, 0),
            height: Height::Content,
            selection: None,
            tap: None,
            lines: None,
            used: 1,
            cell_size: Size::ZERO,
            width: 0,
        }
    }

    /// As many columns as fit cells at least `min_width` wide, in place of a
    /// fixed count.
    pub fn columns_adaptive(mut self, min_width: i32) -> Self {
        self.adaptive = Some(min_width.max(1));
        self
    }

    /// `h` pixels between columns and `v` between rows.
    pub fn spacing(mut self, h: i32, v: i32) -> Self {
        self.spacing = (h.max(0), v.max(0));
        self
    }

    /// Square cells, as large as both the width and the height allow.
    pub fn square(mut self) -> Self {
        self.height = Height::Square;
        self
    }

    /// Cells `h` tall for every `w` wide.
    pub fn aspect(mut self, w: i32, h: i32) -> Self {
        self.height = Height::Aspect(w.max(1), h.max(0));
        self
    }

    /// The cell the screen's cursor is on, passed to it as
    /// [`GridCell::selected`].
    pub fn selection(mut self, index: Option<usize>) -> Self {
        self.selection = index;
        self
    }

    /// Sends `make(index)` for a tap on a cell.
    pub fn on_cell_tap(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.tap = Some(Rc::new(make));
        self
    }

    /// Rules between cells: `minor` pixels wide, and `major` on the outside
    /// and after every `major_every` cells, as on a sudoku board.
    pub fn grid_lines(mut self, minor: i32, major_every: usize, major: i32) -> Self {
        self.lines = Some(Lines {
            minor: minor.max(0),
            every: major_every.max(1),
            major: major.max(0),
        });
        self
    }

    fn rows(&self) -> usize {
        self.count.div_ceil(self.used)
    }

    /// The cells' own rectangle, for the grid laid out at `origin`.
    fn board(&self, origin: Point) -> Rect {
        let (h, v) = self.spacing;
        let (columns, rows) = (self.used as i32, self.rows() as i32);
        let width = columns * self.cell_size.width + (columns - 1).max(0) * h;
        let height = rows * self.cell_size.height + (rows - 1).max(0) * v;
        Rect::new(origin.x + (self.width - width) / 2, origin.y, width, height)
    }

    fn cell_at(&self, board: Rect, index: usize) -> (GridCell, Point) {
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
}

impl Lines {
    /// The width of the rule at `boundary` of `cells`, 0 for none.
    fn width(self, boundary: usize, cells: usize) -> i32 {
        let major = boundary == 0 || boundary == cells || boundary.is_multiple_of(self.every);
        if major { self.major } else { self.minor }
    }

    /// Where the rule at `boundary` starts along an axis of `cells` cells of
    /// `size` with `gap` between: centred in the gap, the outer two inside.
    fn offset(boundary: usize, size: i32, gap: i32, width: i32, extent: i32) -> i32 {
        let edge = boundary as i32 * (size + gap) - if boundary > 0 { gap - gap / 2 } else { 0 };
        (edge - width / 2).clamp(0, (extent - width).max(0))
    }
}

impl<M: 'static, V: View<M>> View<M> for Grid<M, V> {
    fn measure(&mut self, available: Size) {
        let (h, v) = self.spacing;
        self.width = available.width.max(0);
        self.used = match self.adaptive {
            Some(min) => adaptive_columns(self.width, min, h),
            // A short row keeps the cells' width: two covers on a four-wide
            // shelf are two quarter-width cells, not two halves.
            None => self.columns.max(1),
        };
        let columns = self.used as i32;
        let mut width = ((self.width - h * (columns - 1)) / columns).max(0);
        let height = match self.height {
            Height::Square => {
                let rows = self.rows().max(1) as i32;
                width = width.min(((available.height - v * (rows - 1)) / rows).max(0));
                width
            }
            Height::Aspect(w, h) => width * h / w,
            Height::Content if self.count > 0 => {
                let mut first = (self.cell)(self.cell_at(Rect::new(0, 0, 0, 0), 0).0);
                first.measure(Size::new(width, available.height));
                first.size().height
            }
            Height::Content => 0,
        };
        self.cell_size = Size::new(width, height);
    }

    fn size(&self) -> Size {
        Size::new(self.width, self.board(Point::ORIGIN).height())
    }

    fn render(&self, origin: Point) {
        let board = self.board(origin);
        for index in 0..self.count {
            let (cell, at) = self.cell_at(board, index);
            let mut view = (self.cell)(cell);
            view.measure(self.cell_size);
            view.render(at);
        }
        let Some(lines) = self.lines else {
            return;
        };
        let (cell, (h, v)) = (self.cell_size, self.spacing);
        for boundary in 0..=self.used {
            let width = lines.width(boundary, self.used);
            if width > 0 {
                let x = Lines::offset(boundary, cell.width, h, width, board.width());
                Renderer::fill_rect(
                    Rect::new(board.x() + x, board.y(), width, board.height()),
                    true,
                );
            }
        }
        let rows = self.rows();
        for boundary in 0..=rows {
            let width = lines.width(boundary, rows);
            if width > 0 {
                let y = Lines::offset(boundary, cell.height, v, width, board.height());
                Renderer::fill_rect(
                    Rect::new(board.x(), board.y() + y, board.width(), width),
                    true,
                );
            }
        }
    }

    /// One region for the full rows of the board, resolved to a cell from
    /// where the tap landed, and one for a partial last row as wide as its
    /// cells, so a tap on an empty slot is a tap on nothing. A tap in a gap
    /// goes to the cell above and to the left of it.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let Some(make) = self.tap.clone() else {
            return;
        };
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
            let make = make.clone();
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

/// How many columns a grid with [`columns_adaptive(min_width)`](Grid::columns_adaptive)
/// lays out across `width`, `spacing` apart: the count to hand [`step`].
///
/// The same sum the grid does, so a screen moving a cursor with the keys
/// agrees with what is drawn. At least one, however narrow.
pub fn adaptive_columns(width: i32, min_width: i32, spacing: i32) -> usize {
    let (min, spacing) = (min_width.max(1), spacing.max(0));
    ((width.max(0) + spacing) / (min + spacing)).max(1) as usize
}

/// Moves a cursor over `count` cells laid out `columns` wide, for a key.
///
/// With Left and Right keys, those move along a row and Up and Down by a row.
/// Without them every key is Up or Down, which step one cell, so a board with
/// a single pair of keys still reaches every cell. Both wrap. Any other key
/// leaves the cursor where it is.
pub fn step(cursor: usize, count: usize, columns: usize, key: Button) -> usize {
    if count == 0 {
        return 0;
    }
    let (cursor, columns) = (cursor % count, columns.clamp(1, count));
    let two_axes = Input::has_left_right_keys();
    // A row up or down keeps the column. A partial last row has no cell in
    // some columns: going up into it skips it, going down past it wraps.
    let rows = count.div_ceil(columns);
    let (row, column) = (cursor / columns, cursor % columns);
    let cell = |row: usize| row * columns + column;
    match key {
        Button::Up if two_axes => {
            let up = (row + rows - 1) % rows;
            if cell(up) < count {
                cell(up)
            } else {
                cell((up + rows - 1) % rows)
            }
        }
        Button::Down if two_axes => {
            let down = (row + 1) % rows;
            if cell(down) < count {
                cell(down)
            } else {
                column
            }
        }
        // Moving back is moving forward by all but one, modulo `count`.
        Button::Left | Button::Up => (cursor + count - 1) % count,
        Button::Right | Button::Down => (cursor + 1) % count,
        _ => cursor,
    }
}

#[cfg(test)]
mod tests;
