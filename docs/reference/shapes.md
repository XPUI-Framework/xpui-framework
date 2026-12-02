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

#### `Path::stroke`

Strokes it `width` pixels wide.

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
