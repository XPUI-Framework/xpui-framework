//! A grid of cells built from one closure: a puzzle board, a calendar, a
//! shelf of covers.
//!
//! Cells are lazy. The closure builds a cell's view when the grid is drawn,
//! draws it, and drops it, so a board of 81 cells holds one cell at a time,
//! and taps reach the screen through one region for the whole board.

use alloc::boxed::Box;
use core::marker::PhantomData;

use crate::geometry::{Point, Size};
use crate::host::{Input, Key};
use crate::view::{Interactions, Node, View};

mod cells;
mod lines;
mod mark;

use crate::view::engine::Seal;
use cells::Cells;
use lines::Lines;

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

/// How a grid's columns are counted: a fixed number, or as many as fit
/// cells of a least width, as SwiftUI's `GridItem(.adaptive(minimum:))`.
///
/// Handed to [`Grid::columns`].
///
/// ```rust
/// # use xpui::{Columns, Grid, Rectangle};
/// # xpui::testing::install();
/// // A shelf: as many covers across as fit at least 80 pixels wide.
/// let shelf = Grid::new(1, 12, |_| Rectangle::new()).columns(Columns::adaptive(80));
/// # let _: Grid<(), _> = shelf;
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Columns(Count);

/// What a [`Columns`] holds.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Count {
    Fixed(usize),
    Adaptive(i32),
}

impl Columns {
    /// `count` columns, whatever the width: zero is taken as one.
    pub const fn count(count: usize) -> Self {
        Columns(Count::Fixed(count))
    }

    /// As many columns as fit cells at least `min_width` pixels wide, and at
    /// least one: [`adaptive_columns`] says how many for a width.
    pub const fn adaptive(min_width: i32) -> Self {
        Columns(Count::Adaptive(min_width))
    }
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

/// `count` cells in rows of `columns`, each a view the closure builds.
///
/// It takes the width it is offered and splits it between the columns, less
/// [`spacing`](Grid::spacing) and any outside [rules](Grid::grid_lines). A
/// cell is as tall as the first cell's view unless [`square`](Grid::square)
/// or [`aspect`](Grid::aspect) says otherwise.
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
pub struct Grid<'a, M, V> {
    /// The layout: free of the message and the cell's view, so every grid in
    /// an app shares one copy of its code.
    cells: Cells,
    cell: Builder<'a, M, V>,
    tap: Option<fn(usize) -> M>,
    /// Draws the grid at a point: plain, or with the selection marked, which
    /// only [`mark_selection`](Grid::mark_selection) names, so a grid that
    /// never marks it links none of that.
    paint: fn(&Cells, Point, &dyn Build),
}

/// What builds a grid's cells, seen without their message or view type.
trait Build {
    /// Builds the view of `cell`, lays it out at `size`, draws it at `at`
    /// when there is one, and answers its height.
    fn cell(&self, cell: GridCell, size: Size, at: Option<Point>) -> i32;
}

/// A grid's closure, as a [`Build`].
struct Builder<'a, M, V>(Box<dyn Fn(GridCell) -> V + 'a>, PhantomData<fn() -> M>);

impl<M, V: View<M>> Build for Builder<'_, M, V> {
    fn cell(&self, cell: GridCell, size: Size, at: Option<Point>) -> i32 {
        let mut view = View::lower((self.0)(cell), Seal);
        view.measure(size);
        #[cfg(any(test, feature = "testing"))]
        if at.is_some() {
            let mut declared = Interactions::new(0);
            view.interactions(Point::ORIGIN, &mut declared);
            assert!(
                declared.items().is_empty(),
                "cell {} of a grid asks for a tap of its own, which a grid never \
                 declares: a grid's cells are drawn one at a time and dropped. Send \
                 the cell's message with `Grid::on_cell_tap` instead.",
                cell.index,
            );
        }
        if let Some(at) = at {
            view.render(at);
        }
        view.size().height
    }
}

impl<'a, M, V: View<M>> Grid<'a, M, V> {
    /// `count` cells in rows of `columns`, each built by `cell`. A column
    /// count of zero is taken as one.
    pub fn new(columns: usize, count: usize, cell: impl Fn(GridCell) -> V + 'a) -> Self {
        Grid {
            cells: Cells {
                columns: columns.max(1),
                adaptive: None,
                count,
                spacing: (0, 0),
                height: Height::Content,
                selection: None,
                lines: None,
                used: 1,
                cell_size: Size::ZERO,
                width: 0,
            },
            cell: Builder(Box::new(cell), PhantomData),
            tap: None,
            paint: Cells::draw,
        }
    }

    /// Counts the columns by `columns`, in place of the count
    /// [`new`](Grid::new) was given: `Columns::adaptive(80)` for as many as
    /// fit cells 80 pixels wide.
    pub fn columns(mut self, columns: Columns) -> Self {
        let Columns(count) = columns;
        (self.cells.columns, self.cells.adaptive) = match count {
            Count::Fixed(count) => (count.max(1), None),
            Count::Adaptive(min_width) => (self.cells.columns, Some(min_width.max(1))),
        };
        self
    }

    /// `horizontal` pixels between columns and `vertical` between rows.
    pub fn spacing(mut self, horizontal: i32, vertical: i32) -> Self {
        self.cells.spacing = (horizontal.max(0), vertical.max(0));
        self
    }

    /// Square cells, as large as both the width and the height allow.
    pub fn square(mut self) -> Self {
        self.cells.height = Height::Square;
        self
    }

    /// Cells `height` tall for every `width` wide.
    pub fn aspect(mut self, width: i32, height: i32) -> Self {
        self.cells.height = Height::Aspect(width.max(1), height.max(0));
        self
    }

    /// The cell the screen's cursor is on, passed to it as
    /// [`GridCell::selected`].
    pub fn selection(mut self, index: Option<usize>) -> Self {
        self.cells.selection = index;
        self
    }

    /// Sends `make(index)` for a tap on a cell: the one tap a grid
    /// declares. A cell is drawn and dropped, never walked, so a tap its own
    /// view asks for is never declared; under the `testing` feature it
    /// panics, so a test finds it.
    ///
    /// `make` is a function, such as an enum variant (`Msg::Press`), not a
    /// closure: the index is all a cell's message needs, and a function costs
    /// a grid no allocation, as [`CellGrid::on_cell_tap`](crate::CellGrid::on_cell_tap)
    /// does.
    ///
    /// A tapped cell is selected first and acts a frame later, as every
    /// control a tap reaches is: `make` moves the screen's cursor and keeps
    /// the cell pending, and [`Screen::tick`](crate::Screen::tick) acts on it.
    pub fn on_cell_tap(mut self, make: fn(usize) -> M) -> Self {
        self.tap = Some(make);
        self
    }

    /// Rules between cells: `minor` pixels wide, and `major` on the outside
    /// and after every `major_every` cells, as on a sudoku board.
    ///
    /// The outside rules take room of their own around the cells; the others
    /// are centred in the [`spacing`](Grid::spacing) between them, so a
    /// spacing as wide as `major` keeps every rule off every cell.
    pub fn grid_lines(mut self, minor: i32, major_every: usize, major: i32) -> Self {
        self.cells.lines = Some(Lines {
            minor: minor.max(0),
            every: major_every.max(1),
            major: major.max(0),
            draw: Cells::draw_rules,
        });
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<M: 'static, V: View<M>> crate::view::engine::ANode<M> for Grid<'_, M, V> {}
impl<M: 'static, V: View<M>> Node<M> for Grid<'_, M, V> {
    fn measure(&mut self, available: Size) {
        self.cells.measure(available, &self.cell);
    }

    fn size(&self) -> Size {
        self.cells.size()
    }

    fn render(&self, origin: Point) {
        (self.paint)(&self.cells, origin, &self.cell);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(make) = self.tap {
            self.cells.interactions(origin, make, out);
        }
    }
}

impl<M: 'static, V: View<M>> View<M> for Grid<'_, M, V> {
    crate::view::primitive!(M);
}

/// How many columns a grid with [`Columns::adaptive(min_width)`](Columns::adaptive)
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
pub fn step(cursor: usize, count: usize, columns: usize, key: Key) -> usize {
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
        Key::Up if two_axes => {
            let up = (row + rows - 1) % rows;
            if cell(up) < count {
                cell(up)
            } else {
                cell((up + rows - 1) % rows)
            }
        }
        Key::Down if two_axes => {
            let down = (row + 1) % rows;
            if cell(down) < count {
                cell(down)
            } else {
                column
            }
        }
        // Moving back is moving forward by all but one, modulo `count`.
        Key::Left | Key::Up => (cursor + count - 1) % count,
        Key::Right | Key::Down => (cursor + 1) % count,
        _ => cursor,
    }
}

#[cfg(test)]
mod tests;
