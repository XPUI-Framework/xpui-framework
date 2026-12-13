# Boards

Many targets drawn alike in one rectangle: a puzzle, a game board, a calendar.
A board is one view however many cells it has, and declares one interaction for
all of them, so a 9 × 9 grid costs one closure and one entry in the table
instead of 81 of each.

[Triggers](triggers.md#many-targets-in-one-rectangle) is the trigger a board declares, and
[Interactions](interactions.md) what an entry in the table costs.

## Topics

| | |
|---|---|
| [`CellGrid`](#cellgrid) | A board of `columns` × `rows` square cells, as large as the space it is given allows and centred across it, each painted by a closure given its index and rectangle. |

## `CellGrid`

A board of `columns` × `rows` square cells, as large as the space it is given allows and centred across it, each painted by a closure given its index and rectangle.

```text
pub struct CellGrid<M>
```

Cells are counted along rows from the top left. Each cell is the largest
square that lets the whole board fit the width and height it is offered; the
board reports the full width it was given and the height of its rows, unless
it [hugs](#cellgridhug) its cells.

A tap resolves to the cell under it, worked out from where it landed. The
board is touch only: there is no single focus for the keys to move over, so a
screen keeps its own cursor, moves it in `on_key`, and draws it in `paint`.

| Builder | Sets | When not called |
|---|---|---|
| [`on_cell_tap`](#cellgridon_cell_tap) | the message a tap on a cell sends | taps on the board send nothing |
| [`hug`](#cellgridhug) | as wide as its cells | as wide as it is offered, the board centred across it |

**Example — a board of lights**

```rust
use xpui::{CellGrid, Ink, Pen, Rect, Shape};

#[derive(Clone, Copy)]
enum Msg {
    Press(usize),
}

xpui::testing::install();
let lit = [false; 25];
let ink = |on: bool| if on { Ink::Black } else { Ink::White };
let _board = CellGrid::new(5, 5, move |pen: &Pen, index, cell: Rect| {
    pen.fill(cell, Shape::Rect, ink(lit[index]))
})
.on_cell_tap(Msg::Press);
```

### Creating a board

#### `CellGrid::new`

A board whose cells `paint` draws with the pen, given each one's index and
rectangle. A count of zero is taken as one.

```text
pub fn new(columns: usize, rows: usize, paint: impl Fn(&Pen, usize, Rect) + 'static) -> Self
```

| Parameter | Meaning |
|---|---|
| `columns` | Cells across. Zero is taken as one. |
| `rows` | Cells down. Zero is taken as one. |
| `paint` | Draws one cell, given its index and its rectangle on screen. |

#### `CellGrid::hug`

As wide as its cells, not as all it is offered: for a parent that places the board itself.

```text
pub fn hug(self) -> Self
```

### Responding to input

#### `CellGrid::on_cell_tap`

Sends `make(index)` for a tap on a cell.

```text
pub fn on_cell_tap(self, make: fn(usize) -> M) -> Self
```

The cell is selected first and acts a frame later, as a `Grid`'s is: see
[`Grid::on_cell_tap`](grids.md#gridon_cell_tap).

**See also:** [`Trigger::Located`](triggers.md#many-targets-in-one-rectangle)
