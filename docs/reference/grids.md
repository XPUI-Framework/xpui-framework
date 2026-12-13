# Grids

A grid of cells built from one closure: a puzzle board, a calendar, a shelf
of covers. Cells are lazy: the closure builds a cell's view while the grid is
drawn, draws it and drops it, so a board of 81 cells holds one at a time, and
taps reach the screen through one region for the whole board.

## Topics

| | |
|---|---|
| [`Grid`](#grid) | `count` cells in rows of `columns`, each a view the closure builds. |
| [`GridCell`](#gridcell) | What a grid's closure is told about the cell it builds. |
| [`Columns`](#columns) | How a grid's columns are counted: a fixed number, or as many as fit cells of a least width, as SwiftUI's `GridItem(.adaptive(minimum:))`. |
| [`grid::step`](#layoutgridstep) | Moves a cursor over `count` cells laid out `columns` wide, for a key. |
| [`grid::adaptive_columns`](#layoutgridadaptive_columns) | How many columns an adaptive grid lays out across a width: the count to hand `grid::step`. |

## `Grid`

`count` cells in rows of `columns`, each a view the closure builds.

```text
pub struct Grid<'a, M, V>
```

**Keys stay with the screen.** A grid declares one touch region and no focus
stop. The screen keeps a cursor, moves it in `on_key` with
[`grid::step`](#layoutgridstep), and passes it to
[`selection`](#gridselection), which the closure reads as
`GridCell::selected` and draws however the game wants.

### Members

#### `Grid::new`

`count` cells in rows of `columns`, each built by `cell`. A column count of zero is taken as one.

```text
pub fn new(columns: usize, count: usize, cell: impl Fn(GridCell) -> V + 'a) -> Self
```

#### `Grid::columns`

Counts the columns by `columns`, in place of the count [`new`](Grid::new) was given: `Columns::adaptive(80)` for as many as fit cells 80 pixels wide.

```text
pub fn columns(mut self, columns: Columns) -> Self
```

#### `Grid::spacing`

`horizontal` pixels between columns and `vertical` between rows.

```text
pub fn spacing(mut self, horizontal: i32, vertical: i32) -> Self
```

#### `Grid::square`

Square cells, as large as both the width and the height allow.

```text
pub fn square(mut self) -> Self
```

#### `Grid::aspect`

Cells `height` tall for every `width` wide.

```text
pub fn aspect(mut self, width: i32, height: i32) -> Self
```

#### `Grid::selection`

The cell the screen's cursor is on, passed to it as [`GridCell::selected`].

```text
pub fn selection(mut self, index: Option<usize>) -> Self
```

#### `Grid::mark_selection`

Marks the [`selection`](Grid::selection) in the [`SelectionStyle`](crate::SelectionStyle) in force: a fill behind the cell's view and an outline over it.

```text
pub fn mark_selection(mut self) -> Self
```

The style is the app's, or one set round the grid with
[`selection_style`](crate::Modifiers::selection_style); the
highlight unless either is. The cell's closure still sees `GridCell::selected`, for art of
its own. The mark follows a rect unless the style names a shape, reaches at
most half the gap between cells, and keeps 2 px clear of every rule, inside
the cell where a rule meets or crosses it. A grid that never calls it draws
no mark and links none of the code. It can be called anywhere in the chain.

```rust
# use xpui::{Grid, Ink, Modifiers, Rectangle, SelectionStyle, Shape};
# xpui::testing::install();
# let cursor = 40;
let frame = SelectionStyle::none().stroke(5, Ink::Black).shape(Shape::Rect);
let _board = Grid::<(), _>::new(9, 81, |_| Rectangle::new())
    .square()
    .mark_selection()
    .grid_lines(1, 3, 3)
    .selection(Some(cursor))
    .selection_style(frame);
```

#### `Grid::on_cell_tap`

Sends `make(index)` for a tap on a cell: the one tap a grid declares. A cell is
drawn and dropped, never walked, so a tap its own view asks for is never
declared; under the `testing` feature it panics, so a test finds it.

```text
pub fn on_cell_tap(mut self, make: fn(usize) -> M) -> Self
```

`make` is a function, such as an enum variant (`Msg::Press`), not a closure:
the index is all a cell's message needs, and a function costs a grid no
allocation, as [`CellGrid::on_cell_tap`](boards.md#cellgridon_cell_tap) does.
A grid whose cells stand for something further on, such as a second page of
them, sends the index and has `update` add the offset.

A tapped cell is selected first and acts a frame later, as every control a tap
reaches is: `make` sends a message that moves the screen's cursor to the cell
and keeps it as pending, and [`Screen::tick`](screens.md#screentick) sends the
act on the next frame, after the paint that shows the cell selected. Confirm
needs no wait: the cursor is already drawn where it acts.

#### `Grid::grid_lines`

Rules between cells: `minor` pixels wide, and `major` on the outside and after every `major_every` cells, as on a sudoku board.

```text
pub fn grid_lines(mut self, minor: i32, major_every: usize, major: i32) -> Self
```

The outside rules take room of their own around the cells; the others are
centred in the [`spacing`](#gridspacing) between them, so a spacing as wide
as `major` keeps every rule off every cell.

## `Columns`

How a grid's columns are counted: a fixed number, or as many as fit cells of a least width, as SwiftUI's `GridItem(.adaptive(minimum:))`.

```text
pub struct Columns(Count)
```

Handed to [`Grid::columns`](#gridcolumns). A count is what
[`Grid::new`](#gridnew) takes already; `Columns::count` is for a grid that
chooses between the two at run time.

```rust
use xpui::{Columns, Grid, Rectangle};

# xpui::testing::install();
// A shelf: as many covers across as fit at least 80 pixels wide.
let shelf = Grid::new(1, 12, |_| Rectangle::new()).columns(Columns::adaptive(80));
# let _: Grid<(), _> = shelf;
```

### Members

#### `Columns::count`

`count` columns, whatever the width: zero is taken as one.

```text
pub const fn count(count: usize) -> Self
```

#### `Columns::adaptive`

As many columns as fit cells at least `min_width` pixels wide, and at least one: [`adaptive_columns`] says how many for a width.

```text
pub const fn adaptive(min_width: i32) -> Self
```

## `GridCell`

What a grid's closure is told about the cell it builds.

```text
pub struct GridCell
```

| | |
|---|---|
| `GridCell::index` | Its position, counting along rows from the top left. |
| `GridCell::row` | Its row, from the top. |
| `GridCell::column` | Its column, from the left. |
| `GridCell::selected` | Whether it is the grid's [`selection`](Grid::selection). |


## Moving a cursor

#### `layout::grid::adaptive_columns`

How many columns a grid with [`Columns::adaptive(min_width)`](#columnsadaptive) lays out across `width`, `spacing` apart: the count to hand [`step`](#layoutgridstep).

```text
pub fn adaptive_columns(width: i32, min_width: i32, spacing: i32) -> usize
```

The same sum the grid does, so a screen moving a cursor with the keys agrees
with what is drawn. Pass the width the grid is offered: the content area's,
less any padding around it.

#### `layout::grid::step`

Moves a cursor over `count` cells laid out `columns` wide, for a key.

```text
pub fn step(cursor: usize, count: usize, columns: usize, key: Key) -> usize
```
