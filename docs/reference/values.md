# Values

Views that show a value, for statistics and progress: a bar with its
figure or a ring while the share is unknown, a title and its value on one line, a captioned box around a group, a
statistic in a tile, and numbers in seven-segment digits. Each takes the width
it is offered, so a column or a grid of them lines up.

## Topics

| | |
|---|---|
| [`ProgressView`](#progressview) | Progress: a bar with its figure, or a ring while the share is unknown. |
| [`ProgressBarStyle`](#progressbarstyle) | How the bar of a [`Linear`](crate::Linear) progress view is drawn: the theme's, or a track with the part done filled over it. |
| [`BoxStyle`](#boxstyle) | How a [`GroupBox`](crate::GroupBox) or a [`StatTile`](crate::StatTile) is outlined: the radius of its corners, and its stroke's width and ink. |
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

#### `ProgressView::bar_style`

Draws the bar in `style` rather than as the theme does.

```text
pub fn bar_style(mut self, style: ProgressBarStyle) -> Self
```

A [`ProgressBarStyle`](#progressbarstyle) is a value, so a screen keeps its
own as a `const` and every bar on it agrees. Without one, the bar is the
theme's.

```rust
# use xpui::{ProgressBarStyle, ProgressView, Shape};
# xpui::testing::install();
ProgressView::percent(37).bar_style(ProgressBarStyle::filled().shape(Shape::Capsule));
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

## `ProgressBarStyle`

How the bar of a [`Linear`](crate::Linear) progress view is drawn: the theme's, or a track with the part done filled over it.

```text
pub struct ProgressBarStyle
```

Start from [`themed`](#progressbarstylethemed), the default, or
[`filled`](#progressbarstylefilled) and change what differs; a change to
`themed` is that change to `filled`. A [`Shape::Rect`](renderer.md#shape) fill
is as wide as the share done, 1 pixel at least above zero; a
[`Shape::Capsule`](renderer.md#shape) fill is never narrower than the bar is
tall above zero, so a small value is a round dot rather than a sliver, and
past that it is the share. A zero value fills nothing but the track, and a
zero total draws nothing. Like [`SelectionStyle`](modifiers.md#selectionstyle),
it is a `Copy` value built by `const fn`s, so a screen keeps its style in a
`const`.

The theme's bar is drawn by the host, as its own bars are. Every other style
is drawn by XPUI with the host's shapes: the track across the bar, the part
done over it from the leading edge, as tall as the bar and in the same shape,
then the outline over both. An app that never names a style other than the
theme's links none of that drawing.

**Example — a reading bar**

```rust
use xpui::{Ink, ProgressBarStyle, ProgressView, Shape, VStack, vstack};

// A light grey capsule, the part read black, with no outline.
const READ: ProgressBarStyle = ProgressBarStyle::filled()
    .track(Ink::LightGrey)
    .fill(Ink::Black)
    .shape(Shape::Capsule)
    .no_stroke();

# xpui::testing::install();
let books: VStack<()> = vstack![8;
    ProgressView::percent(37).bar_style(READ),
    ProgressView::percent(4).label("").bar_style(READ),
];
```

### Presets

#### `ProgressBarStyle::themed`

The theme's bar, the default: drawn by the host as its own bars are.

```text
pub const fn themed() -> Self
```

#### `ProgressBarStyle::filled`

Drawn by XPUI: an [`Ink::LightGrey`] track, the part done [`Ink::Black`] over it, square, with no outline.

```text
pub const fn filled() -> Self
```

### Changing a style

#### `ProgressBarStyle::track`

`ink` across the whole bar, under the part done.

```text
pub const fn track(mut self, ink: Ink) -> Self
```

#### `ProgressBarStyle::fill`

The part done in `ink`.

```text
pub const fn fill(mut self, ink: Ink) -> Self
```

#### `ProgressBarStyle::shape`

The track, the part done and the outline in `shape`: [`Shape::Rect`], the default, or [`Shape::Capsule`].

```text
pub const fn shape(mut self, shape: Shape) -> Self
```

A [`Shape::Rounded`](renderer.md#shape) fill is at least twice its radius wide
above zero, up to the bar's height.

#### `ProgressBarStyle::stroke`

An outline `width` pixels wide in `ink`, inside the bar's edge, over the track and the part done; 0 wide, none.

```text
pub const fn stroke(mut self, width: i32, ink: Ink) -> Self
```

#### `ProgressBarStyle::no_stroke`

No outline.

```text
pub const fn no_stroke(mut self) -> Self
```

## `BoxStyle`

How a [`GroupBox`](crate::GroupBox) or a [`StatTile`](crate::StatTile) is outlined: the radius of its corners, and its stroke's width and ink.

```text
pub struct BoxStyle
```

Start from [`themed`](#boxstylethemed), the default, and change what
differs: a part left unset keeps the theme's, so `themed().radius(8)` changes
the corners alone. A box's outline is what draws it, so it is always at least
1 pixel wide. Like [`ProgressBarStyle`](#progressbarstyle), it is a `Copy`
value built by `const fn`s, so a screen keeps its style in a `const` and every
box on it agrees. Without one, a box is the theme's, as before.

**Example — sections with rounder corners**

```rust
use xpui::{BoxStyle, GroupBox, Ink, StatTile, Text, VStack, vstack};

// The theme's outline, its corners rounded to 8 pixels.
const SECTION: BoxStyle = BoxStyle::themed().radius(8);

# xpui::testing::install();
let page: VStack<()> = vstack![8;
    StatTile::new("Pages", "1,204").box_style(SECTION),
    GroupBox::new("Most read", Text::new("Middlemarch")).box_style(SECTION),
    StatTile::new("Streak", "12 days").box_style(SECTION.stroke(2, Ink::Black)),
];
```

### Presets

#### `BoxStyle::themed`

The theme's box, the default: its corners rounded to half the room it leaves inside, outlined 1 pixel wide in [`Ink::Black`].

```text
pub const fn themed() -> Self
```

### Changing a style

#### `BoxStyle::radius`

The corners rounded to `radius` pixels; 0 or less, square.

```text
pub const fn radius(mut self, radius: i32) -> Self
```

#### `BoxStyle::stroke`

An outline `width` pixels wide, 1 at least, in `ink`, inside the box's edge.

```text
pub const fn stroke(mut self, width: i32, ink: Ink) -> Self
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

#### `GroupBox::box_style`

Outlines the box in `style` rather than as the theme does.

```text
pub fn box_style(mut self, style: BoxStyle) -> Self
```

A [`BoxStyle`](#boxstyle) changes the corners and the outline alone: the
caption, the content and the room round them stay where they were.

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

#### `StatTile::box_style`

Outlines the tile in `style` rather than as the theme does.

```text
pub fn box_style(mut self, style: BoxStyle) -> Self
```

A [`BoxStyle`](#boxstyle) changes the corners and the outline alone: the
caption and the figure stay where they were.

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
