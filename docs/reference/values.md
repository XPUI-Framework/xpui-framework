# Values

Views that show a value, for statistics and progress: a bar with its
figure or a ring while the share is unknown, a title and its value on one line, a captioned box around a group, a
statistic in a tile, and numbers in seven-segment digits. Each takes the width
it is offered, so a column or a grid of them lines up.

## Topics

| | |
|---|---|
| [`ProgressView`](#progressview) | Progress: a bar with its figure, or a ring while the share is unknown. |
| [`LabeledContent`](#labeledcontent) | A title on the left and its value on the right, on one line: a setting's state, a statistic, a file's size. |
| [`GroupBox`](#groupbox) | A box with a small caption, holding a group of views: a chart and what it counts, a book and its progress. |
| [`StatTile`](#stattile) | A statistic in a box: a small caption saying what it counts, and the figure under it in the display font. |
| [`SegmentDigits`](#segmentdigits) | A number in seven-segment digits: a die's total, a puzzle's cell, a clock. Each digit is twice as tall as it is wide, a quarter of a digit apart. |

## `ProgressView`

Progress: a bar with its figure, or a ring while the share is unknown.

```text
pub struct ProgressView<'a, Style = Linear>
```

As SwiftUI's: [`new`](#progressviewnew) has no value and is
[`Circular`](#circular), a ring of dots as tall as a line of body text, its
label after it; [`value`](#progressviewvalue) is [`Linear`](#linear), a bar
taking the width it is offered, "62%" after it unless labelled. The figure's
room is as wide as "100%", so a column of bars lines up.
[`progress_view_style`](#progressviewprogress_view_style) picks the other.

The ring moves only by [`step`](#progressviewstep): a panel that cannot
animate shows it until the screen is drawn without it, so it says "busy" and
nothing more, a dot on each time the work reports. Work whose share done is
known is a bar.

```rust
# use xpui::{Linear, ProgressView};
# xpui::testing::install();
ProgressView::percent(62);
ProgressView::value(3, 12).label("3 of 12");
ProgressView::new().label("Opening…");
ProgressView::new().progress_view_style(Linear);
```

#### `ProgressView::new`

Work under way of no known length: a ring, unlabelled.

```text
pub fn new() -> Self
```

#### `ProgressView::step`

The ring with its inked dots moved `step` places on, clockwise.

```text
pub fn step(mut self, step: u32) -> Self
```

Pass a count the screen keeps and bumps in `update` on each progress report it
already gets, a download's say: the ring moves when the work does, never on a
timer, and the same count draws the same ring. Eight steps go round once. The
SwiftUI parallel is `ProgressView()`, whose spinner turns on its own; a panel
that cannot animate turns it a step per report.

```rust
# use xpui::ProgressView;
# xpui::testing::install();
# let reports = 3;
ProgressView::new().step(reports);
```

#### `ProgressView::value`

`current` out of `total`, labelled with the percentage.

```text
pub fn value(current: u32, total: u32) -> Self
```

#### `ProgressView::percent`

`percent` out of 100.

```text
pub fn percent(percent: u32) -> Self
```

#### `ProgressView::height`

The bar `height` pixels tall, rather than as the theme draws it.

```text
pub fn height(self, height: i32) -> Self
```

![Three progress bars: 120 of 340 and 72% at the theme's height, then 72% again at 16 pixels](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/indicators_progress_bar.png)

The theme's height matches the device's own bars; prefer it, and set one for a
bar that is the main thing on its screen. A zero `total` draws an empty bar of
the same size, so the layout round it does not move when the total arrives.
With an empty [`label`](#progressviewlabel) the bar is all there is, across the
whole width it is offered.

**Example — reading progress**

```rust
use xpui::{NavigationScreen, ProgressView, Screen, Text, View, vstack};

struct Chapter {
    page: u32,
    pages: u32,
    // Built in `update`, when the page changes, never in `body`.
    label: String,
}

#[derive(Clone, Copy)]
enum Msg {
    NextPage,
}

impl Screen for Chapter {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        NavigationScreen::new(vstack![16;
            Text::new(self.label.clone()),
            ProgressView::value(self.page, self.pages).label(""),
        ])
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::NextPage => {
                self.page = (self.page + 1).min(self.pages);
                self.label = format!("Page {} of {}", self.page, self.pages);
            }
        }
    }

    fn title(&self) -> Option<&'static str> {
        Some("Chapter 3")
    }
}

let mut screen = Chapter { page: 119, pages: 340, label: String::new() };
screen.update(Msg::NextPage);
assert_eq!(screen.label, "Page 120 of 340");
```

**Example — a download in percent**

```rust
use xpui::{ProgressView, Text, VStack, vstack};

#[derive(Clone, Copy)]
enum Msg {}

# xpui::testing::install();
let downloaded = 72;
let status: VStack<Msg> = vstack![8;
    Text::new("Downloading"),
    ProgressView::percent(downloaded).label(""),
];
```

**Example — a heavier bar**

```rust
use xpui::{ProgressView, Size};
use xpui::testing::Node;

xpui::testing::install();
let mut bar = xpui::testing::lower(ProgressView::percent(72).label("").height(16));
Node::<()>::measure(&mut bar, Size::new(480, 800));
assert_eq!(Node::<()>::size(&bar), Size::new(480, 16));
```

#### `ProgressView::label`

Labels it `label` rather than with the percentage.

```text
pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self
```

An empty label leaves the bar alone: across the whole width, and only as tall
as the bar, with no line kept for a figure.

#### `ProgressView::progress_view_style`

Draws it in `style`: [`Linear`](#linear) or [`Circular`](#circular).

```text
pub fn progress_view_style<Other>(self, style: Other) -> ProgressView<'a, Other>
```

A ring shows no value; a bar with none is empty.

#### `Linear`

The bar style of a [`ProgressView`](#progressview), SwiftUI's `.linear`.

```text
pub struct Linear
```

A style is a type, so an app showing only rings links no bar, and one showing
only bars no ring.

#### `Circular`

The ring style of a [`ProgressView`](#progressview), SwiftUI's `.circular`.

```text
pub struct Circular
```

## `LabeledContent`

A title on the left and its value on the right, on one line: a setting's state, a statistic, a file's size.

```text
pub struct LabeledContent<'a>
```

#### `LabeledContent::new`

`title`, then `value` against the trailing edge.

```text
pub fn new(title: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self
```

#### `LabeledContent::value_style`

Changes the value's text: bold, small, grey, in its own font.

```text
pub fn value_style(mut self, style: impl FnOnce(Text<'a>) -> Text<'a>) -> Self
```

## `GroupBox`

A box with a small caption, holding a group of views: a chart and what it counts, a book and its progress.

```text
pub struct GroupBox<'a, M>
```

#### `GroupBox::new`

A box captioned `caption`, holding `content`.

```text
pub fn new(caption: impl Into<Cow<'a, str>>, content: impl View<M> + 'a) -> Self where M: 'static,
```


#### `GroupBox::accessory`

`view` at the right of the caption.

```text
pub fn accessory(self, view: impl View<M> + 'a) -> Self where M: 'static,
```

## `StatTile`

A statistic in a box: a small caption saying what it counts, and the figure under it in the display font.

```text
pub struct StatTile<'a>
```

#### `StatTile::new`

A tile reading `value`, captioned `caption`.

```text
pub fn new(caption: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self
```

## `SegmentDigits`

A number in seven-segment digits: a die's total, a puzzle's cell, a clock. Each digit is twice as tall as it is wide, a quarter of a digit apart.

```text
pub struct SegmentDigits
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

#### `SegmentDigits::thickness`

Draws its segments `thickness` pixels thick, rather than a fifth of the digit's width (at least 3, but at most a third, so a small digit's openings stay open).

```text
pub fn thickness(mut self, thickness: i32) -> Self
```

#### `SegmentDigits::foreground`

Draws in `ink`.

```text
pub fn foreground(mut self, ink: Ink) -> Self
```
