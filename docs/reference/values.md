# Values

Views that show a value, for statistics and progress: a bar with its
figure, a title and its value on one line, a captioned box around a group, a
statistic in a tile, and numbers in seven-segment digits. Each takes the width
it is offered, so a column or a grid of them lines up.

## Topics

| | |
|---|---|
| [`ProgressView`](#progressview) | A progress bar with its figure after it: "62%" unless told otherwise. |
| [`LabeledContent`](#labeledcontent) | A title on the left and its value on the right, on one line: a setting's state, a statistic, a file's size. |
| [`GroupBox`](#groupbox) | A box with a small caption, holding a group of views: a chart and what it counts, a book and its progress. |
| [`StatTile`](#stattile) | A statistic in a box: a small caption saying what it counts, and the figure under it in the display font. |
| [`SegmentDigits`](#segmentdigits) | A number in seven-segment digits: a die's total, a puzzle's cell, a clock. Each digit is twice as tall as it is wide, a quarter of a digit apart. |

## `ProgressView`

A progress bar with its figure after it: "62%" unless told otherwise.

```text
pub struct ProgressView<M>
```

#### `ProgressView::new`

`current` out of `total`, labelled with the percentage.

```text
pub fn new(current: u32, total: u32) -> Self
```

#### `ProgressView::percent`

`percent` out of 100.

```text
pub fn percent(percent: u32) -> Self
```

#### `ProgressView::label`

Labels it `label` rather than with the percentage.

```text
pub fn label(mut self, label: impl Into<String>) -> Self
```

An empty label leaves the bar alone: across the whole width, and only as tall
as the bar, with no line kept for a figure.

## `LabeledContent`

A title on the left and its value on the right, on one line: a setting's state, a statistic, a file's size.

```text
pub struct LabeledContent<M>
```

#### `LabeledContent::new`

`title`, then `value` against the trailing edge.

```text
pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self
```

#### `LabeledContent::value_style`

Changes the value's text: bold, small, grey, in its own font.

```text
pub fn value_style(mut self, style: impl FnOnce(Text) -> Text) -> Self
```

## `GroupBox`

A box with a small caption, holding a group of views: a chart and what it counts, a book and its progress.

```text
pub struct GroupBox<'a, M>
```

#### `GroupBox::new`

A box captioned `caption`, holding `content`.

```text
pub fn new(caption: impl Into<String>, content: impl Element<M> + 'a) -> Self where M: 'static,
```


#### `GroupBox::accessory`

`view` at the right of the caption.

```text
pub fn accessory(self, view: impl Element<M> + 'a) -> Self where M: 'static,
```

## `StatTile`

A statistic in a box: a small caption saying what it counts, and the figure under it in the display font.

```text
pub struct StatTile<M>
```

#### `StatTile::new`

A tile reading `value`, captioned `caption`.

```text
pub fn new(caption: impl Into<String>, value: impl Into<String>) -> Self
```

## `SegmentDigits`

A number in seven-segment digits: a die's total, a puzzle's cell, a clock. Each digit is twice as tall as it is wide, a quarter of a digit apart.

```text
pub struct SegmentDigits<M>
```

#### `SegmentDigits::new`

`value`, in as many digits as it has.

```text
pub fn new(value: u32) -> Self
```

#### `SegmentDigits::digit_width`

Each digit `width` pixels wide and twice that tall, whatever it is offered.

```text
pub fn digit_width(mut self, width: i32) -> Self
```

#### `SegmentDigits::min_digits`

Sized as if it had at least `count` digits, so the number keeps its size as it changes: a die's roll from 7 to 100, a score past 9. It is as wide as its own digits still. A [`digit_width`](#segmentdigitsdigit_width) fixes the size, and this then changes nothing.

```text
pub fn min_digits(mut self, count: u8) -> Self
```

#### `SegmentDigits::stroke`

Strokes `stroke` pixels thick, rather than a fifth of the digit's width (at least 3, but at most a third, so a small digit's openings stay open).

```text
pub fn stroke(mut self, stroke: i32) -> Self
```

#### `SegmentDigits::stroke_fraction`

Strokes `part` / `whole` of the digit's width thick, so the weight keeps to the size: a heavy clue at a third, a light entry at a seventh, on every panel. At least 2 pixels, but at most a third of the width, so the openings stay open; `whole` of zero or less leaves the default.

```text
pub fn stroke_fraction(mut self, part: i32, whole: i32) -> Self
```

#### `SegmentDigits::foreground`

Draws in `ink`.

```text
pub fn foreground(mut self, ink: Ink) -> Self
```
