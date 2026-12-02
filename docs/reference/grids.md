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
| [`grid::step`](#layoutgridstep) | Moves a cursor over `count` cells laid out `columns` wide, for a key. |
| [`grid::adaptive_columns`](#layoutgridadaptive_columns) | How many columns an adaptive grid lays out across a width: the count to hand `grid::step`. |

## `Grid`

`count` cells in rows of `columns`, each a view the closure builds.

```text
pub struct Grid<M, V>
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
pub fn new(columns: usize, count: usize, cell: impl Fn(GridCell) -> V + 'static) -> Self
```

#### `Grid::columns_adaptive`

As many columns as fit cells at least `min_width` wide, in place of a fixed count.

```text
pub fn columns_adaptive(mut self, min_width: i32) -> Self
```

#### `Grid::spacing`

`h` pixels between columns and `v` between rows.

```text
pub fn spacing(mut self, h: i32, v: i32) -> Self
```

#### `Grid::square`

Square cells, as large as both the width and the height allow.

```text
pub fn square(mut self) -> Self
```

#### `Grid::aspect`

Cells `h` tall for every `w` wide.

```text
pub fn aspect(mut self, w: i32, h: i32) -> Self
```

#### `Grid::selection`

The cell the screen's cursor is on, passed to it as [`GridCell::selected`].

```text
pub fn selection(mut self, index: Option<usize>) -> Self
```

#### `Grid::on_cell_tap`

Sends `make(index)` for a tap on a cell.

```text
pub fn on_cell_tap(mut self, make: impl Fn(usize) -> M + 'static) -> Self
```

#### `Grid::grid_lines`

Rules between cells: `minor` pixels wide, and `major` on the outside and after every `major_every` cells, as on a sudoku board.

```text
pub fn grid_lines(mut self, minor: i32, major_every: usize, major: i32) -> Self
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

How many columns a grid with [`columns_adaptive(min_width)`](#gridcolumns_adaptive) lays out across `width`, `spacing` apart: the count to hand [`step`](#layoutgridstep).

```text
pub fn adaptive_columns(width: i32, min_width: i32, spacing: i32) -> usize
```

The same sum the grid does, so a screen moving a cursor with the keys agrees
with what is drawn. Pass the width the grid is offered: the content area's,
less any padding around it.

#### `layout::grid::step`

Moves a cursor over `count` cells laid out `columns` wide, for a key.

```text
pub fn step(cursor: usize, count: usize, columns: usize, key: Button) -> usize
```
