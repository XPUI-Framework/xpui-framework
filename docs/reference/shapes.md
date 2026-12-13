# Shapes

Shapes as views: a rectangle, a rounded one, a capsule and a circle, filled or
outlined, and a path through points on a small grid. All are flexible on both
axes, as in SwiftUI: they take the space they are given, so size one with
`frame`, or put it behind a view with `background`.

## Topics

| | |
|---|---|
| [`Rectangle`](#rectangle) | A rectangle filling the space it is given. |
| [`RoundedRectangle`](#roundedrectangle) | A rectangle with rounded corners, filling the space it is given. |
| [`Capsule`](#capsule) | A pill: a rectangle with fully round ends, filling the space it is given. |
| [`Circle`](#circle) | The largest circle that fits the space it is given, centred in it. |
| [`Path`](#path) | A line through points on a `grid` × `grid` square, scaled to fit the space it is given. |

## `Rectangle`

A rectangle filling the space it is given.



```text
pub struct Rectangle(/* private fields */)
```

### Members

#### `Rectangle::new`

A rectangle, filled in ink.

```text
pub fn new() -> Self
```

#### `Rectangle::fill`

Fills the rectangle in `ink`; filled in ink until this or [`stroke`](#rectanglestroke) is called.

```text
pub fn fill(self, ink: Ink) -> Self
```

#### `Rectangle::stroke`

Outlines it instead, `width` pixels wide, inside its bounds.

```text
pub fn stroke(self, width: i32) -> Self
```

#### `Rectangle::stroke_ink`

The ink an outline is drawn in; ink unless this is called.

```text
pub fn stroke_ink(self, ink: Ink) -> Self
```

## `RoundedRectangle`

A rectangle with rounded corners, filling the space it is given.



```text
pub struct RoundedRectangle(/* private fields */)
```

### Members

#### `RoundedRectangle::new`

A rectangle whose corners are rounded to `radius`, filled in ink.

```text
pub fn new(radius: i32) -> Self
```

#### `RoundedRectangle::fill`

Fills the rounded rectangle in `ink`; filled in ink until this or [`stroke`](#roundedrectanglestroke) is called.

```text
pub fn fill(self, ink: Ink) -> Self
```

#### `RoundedRectangle::stroke`

Outlines it instead, `width` pixels wide, inside its bounds.

```text
pub fn stroke(self, width: i32) -> Self
```

#### `RoundedRectangle::stroke_ink`

The ink an outline is drawn in; ink unless this is called.

```text
pub fn stroke_ink(self, ink: Ink) -> Self
```

## `Capsule`

A pill: a rectangle with fully round ends, filling the space it is given.



```text
pub struct Capsule(/* private fields */)
```

### Members

#### `Capsule::new`

A capsule, filled in ink.

```text
pub fn new() -> Self
```

#### `Capsule::fill`

Fills the capsule in `ink`; filled in ink until this or [`stroke`](#capsulestroke) is called.

```text
pub fn fill(self, ink: Ink) -> Self
```

#### `Capsule::stroke`

Outlines it instead, `width` pixels wide, inside its bounds.

```text
pub fn stroke(self, width: i32) -> Self
```

#### `Capsule::stroke_ink`

The ink an outline is drawn in; ink unless this is called.

```text
pub fn stroke_ink(self, ink: Ink) -> Self
```

## `Circle`

The largest circle that fits the space it is given, centred in it.



```text
pub struct Circle(/* private fields */)
```

### Members

#### `Circle::new`

A circle, filled in ink.

```text
pub fn new() -> Self
```

#### `Circle::fill`

Fills the circle in `ink`; filled in ink until this or [`stroke`](#circlestroke) is called.

```text
pub fn fill(self, ink: Ink) -> Self
```

#### `Circle::stroke`

Outlines it instead, `width` pixels wide, inside its bounds.

```text
pub fn stroke(self, width: i32) -> Self
```

#### `Circle::stroke_ink`

The ink an outline is drawn in; ink unless this is called.

```text
pub fn stroke_ink(self, ink: Ink) -> Self
```

## `Path`

A line through points on a `grid` × `grid` square, scaled to fit the space it is given: a tick, a cross, a die's outline, an arrow.

```text
pub struct Path
```

### Members

#### `Path::new`

A path through `points`, each on a `grid` × `grid` square.

```text
pub fn new(points: &'static [(i8, i8)], grid: i8) -> Self
```

#### `Path::closed`

Joins the last point back to the first.

```text
pub fn closed(mut self) -> Self
```

#### `Path::square`

Keeps the grid square: scaled by the shorter side of the space it is given and centred in it, as a [`Circle`](#circle) is, rather than stretched to fill it. A die's outline over its name stays a die.

```text
pub fn square(mut self) -> Self
```

#### `Path::stroke`

Strokes it `width` pixels wide, at least one, whatever [`line_width`](modifiers.md#modifiersline_width) is in force round it.

A path with no width of its own draws at the width of the nearest
[`line_width`](modifiers.md#modifiersline_width) round it, else at the theme's
[`Stroke`](theme.md), a pixel unless the backend says otherwise. Named here,
its width is its own: `Path::stroke(1)` is one pixel under any `.line_width`.
A wide stroke stays inside the space the path is given, as every XPUI
stroke does: SwiftUI's `strokeBorder`, not its `stroke`.

```text
pub fn stroke(mut self, width: i32) -> Self
```

#### `Path::stroke_ink`

Strokes it in `ink`: black unless told otherwise.

```text
pub fn stroke_ink(mut self, ink: Ink) -> Self
```

#### `Path::fill`

Fills the outline in `ink` instead of stroking it, as the shapes' `fill` does.

```text
pub fn fill(mut self, ink: Ink) -> Self
```

## `Canvas`

Draws with `draw(pen, bounds)` in whatever room it is offered, as a shape does:
art, a game's board, a chart's curve. It lays nothing out: it takes what it is
given, and nothing of an unbounded axis.

**It clips its pen to its bounds**, so art drawn past the edge is cut there
and a component never paints outside its frame. Inside a `ScrollView` the
clip is its bounds intersected with the viewport.

```text
pub struct Canvas<F>
```

#### `Canvas::new`

A canvas drawn by `draw`, handed the pen and its bounds.

```text
pub fn new(draw: F) -> Self
```

#### `Canvas::sized`

The canvas at the size `measure` states for the room it is offered, rather than
all of that room: art whose size follows from what fits, as a row of digits
that keeps its proportions does.

```text
pub fn sized<S: Fn(Size) -> Size>(self, measure: S) -> SizedCanvas<F, S>
```

`measure` is handed the room the canvas is offered, and returns the size it
takes. `SegmentDigits` is one: its digits keep their proportions, as large as
fit.

**Example — a square, as large as fits**

```rust
use xpui::prelude::*;
use xpui::{Canvas, Pen, Rect, Size};

# xpui::testing::install();
let square = Canvas::new(|pen: &Pen, bounds: Rect| pen.fill(bounds, Shape::Rect, Ink::Black))
    .sized(|offered: Size| {
        let side = offered.width.min(offered.height);
        Size::new(side, side)
    });
let _: HStack<()> = hstack![0; square];
```

## `modified::SizedCanvas`

A `Canvas` at a size of its own: built by `Canvas::sized`.

```text
pub struct SizedCanvas<F, S>
```

## `Pen`

What a `Canvas` draws with: shapes, lines and pictures, in ink.

```text
pub struct Pen
```

Art only: shapes, lines and pictures, in ink. A label is a `Text` in the
body, beside the canvas, so it is measured, wrapped and reported. A
[`focus_mark`](modifiers.md#modifiersfocus_mark) and a
[`CellGrid`](boards.md#cellgrid) cell are handed the same pen.

#### `Pen::fill`

Fills `shape` inside `rect` in `ink`.

```text
pub fn fill(&self, rect: Rect, shape: Shape, ink: Ink)
```

#### `Pen::stroke`

Outlines `shape` inside `rect`, `width` pixels wide, in `ink`; a hairline,
`width` 1, as wide as a glyph's pen draws one.

```text
pub fn stroke(&self, rect: Rect, shape: Shape, width: i32, ink: Ink)
```

#### `Pen::line`

A line from `from` to `to`, `width` pixels wide, in `ink`; a black hairline,
`width` 1, as wide as a glyph's pen draws one.

```text
pub fn line(&self, from: Point, to: Point, width: i32, ink: Ink)
```

#### `Pen::fill_triangle`

The triangle `first`, `second`, `third`, filled in `ink`.

```text
pub fn fill_triangle(&self, first: Point, second: Point, third: Point, ink: Ink)
```

#### `Pen::image`

A one-bit bitmap of `size`, rows of whole bytes, most significant bit first, as
an `Image` takes, with its top-left corner at `origin`. A clear bit is ink and a
set bit is paper, the inverse of the usual convention. Draws nothing when
`data` is too short for `size`.

```text
pub fn image(&self, origin: Point, data: &[u8], size: Size)
```
