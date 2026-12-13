# Buttons

The controls a screen is built from: a capsule button, a bar's glyph button,
an icon with a title, the way back, a badge, and a list of tags. Each is drawn from the shared shapes and text, so
every backend draws the same thing. The ones that act, a push button and the
way back, are as tall as the bar, so a finger can find them; a label, a
badge and a tag are as tall as what they show.

## Topics

| | |
|---|---|
| [`Button`](#button) | A button: a label in a capsule as tall as the screen's bar, that sends a message when tapped or confirmed. |
| [`BarButton`](#barbutton) | A button for the bar's [`toolbar`](crate::NavigationScreen::toolbar): a small glyph, never a title in a capsule. |
| [`Label`](#label) | An icon and a title, as one view. |
| [`BackButton`](#backbutton) | The arrow back and a bold title, as one tap target as tall as the bar. |
| [`Badge`](#badge) | A short label on a rounded plaque, its state shown by the plaque itself rather than described in a sentence: a row's clue, a count, a tag. |
| [`TagList`](#taglist) | Short labels in outlined capsules, as many to a line as fit and the rest on the lines below: a book's categories, a recipe's diets; shown, or each a control of its own. |

## `Button`

A button: a label in a capsule as tall as the screen's bar, that sends a message when tapped or confirmed.

```text
pub struct Button<'a, M>
```

#### `Button::new`

A button titled `title` that sends `message`.

```text
pub fn new(title: impl Into<Cow<'a, str>>, message: M) -> Self
```

#### `Button::label`

A button showing `view` rather than a title, that sends `message`.

```text
pub fn label(view: impl View<M> + 'a, message: M) -> Self where M: 'static,
```

#### `Button::style`

Draws it in `style`.

```text
pub fn style(self, style: ButtonStyle) -> Self
```

#### `ButtonStyle`

How a [`Button`](#button) is drawn.

```text
pub enum ButtonStyle
```

| | |
|---|---|
| `ButtonStyle::Plain` | Its label alone: for a secondary action set among others. |
| `ButtonStyle::Bordered` | A 2-pixel capsule outline: every action but the one next step. |
| `ButtonStyle::Prominent` | A solid capsule with light text: the screen's one next step. |

## `BarButton`

A button for the bar's [`toolbar`](crate::NavigationScreen::toolbar): a small glyph, never a title in a capsule.

```text
pub struct BarButton<'a, M>
```

The screen standards keep the bar uncrowded: a text action goes in the
screen's body. `name` says what the button does, for tests and for whatever
reads the screen aloud, and a report gives it as the button's label, with
`style=icon`. The glyph is three fifths of the bar's height, in the middle of
a square as tall as the bar, marked while it holds focus. On a board
with a touchscreen a tap reaches it anywhere from the panel's top edge down
to the rule, and halfway to its neighbours.

The glyph is a function that draws with a [`Pen`](crate::Pen) in the square
it is handed, so an app links the glyphs it names and no others: its own, or
its chrome's, as `xpui_chrome::glyph::search`. Its hairlines and rings,
`width` 1 on the pen, come out as heavy as the
[`.line_width`](modifiers.md#modifiersline_width) round the bar, else the theme's
[`ThemeMetric::Stroke`](theme.md), so one setting thickens every glyph in the
bar. They are never under 2 pixels: a slanted hairline breaks up on the
dots of the [highlight](modifiers.md#selectionstylehighlight) behind a
focused button.

```rust
use xpui::prelude::*;
use xpui::{BarButton, NavigationScreen, Pen, Point, Rect};

/// A lens: a ring up and to the left, and its handle.
fn lens(pen: &Pen, bounds: Rect) {
    let edge = bounds.width() * 2 / 3;
    pen.stroke(Rect::new(bounds.x(), bounds.y(), edge, edge), Shape::Circle, 1, Ink::Black);
    let corner = Point::new(bounds.right() - 1, bounds.bottom() - 1);
    pen.line(Point::new(bounds.x() + edge - 3, bounds.y() + edge - 3), corner, 1, Ink::Black);
}

# #[derive(Clone)]
# enum Msg { Search, Help }
# xpui::testing::install();
# let _: NavigationScreen<Msg> =
NavigationScreen::new(Text::new("Catalog")).toolbar([
    BarButton::new(lens, "Search", Msg::Search),
    BarButton::help(Msg::Help),
])
# ;
```

#### `BarButton::new`

A button showing `glyph`, named `name`, that sends `message`.

```text
pub fn new(glyph: fn(&Pen, Rect), name: &'a str, message: M) -> Self
```

#### `BarButton::help`

The `?` button, named "Help", that sends `message`: a question mark in a ring, drawn as any other glyph is. A toolbar puts it last.

```text
pub fn help(message: M) -> Self
```

#### `BarButton::shown`

Shows the button, or not: hidden, it takes no room in the bar, and the call that makes it can stay where it is.

```text
pub fn shown(self, shown: bool) -> Self
```

## `Label`

An icon and a title, as one view.

```text
pub struct Label<'a, M>
```

The icon is any view, through [`Label::with_icon`](#labelwith_icon): an icon
of the app's chrome, such as `xpui_chrome::icon::Book`, an `Image` or a
`Text`. An app links only the icons it names. `Label::new` asks the host for
an icon by `IconRef`, and the host's `draw_icon` links every icon it draws.

#### `Label::with_icon`

`icon` beside `title`, any view: SwiftUI's `Label(title:icon:)`.

```text
pub fn with_icon(title: impl Into<Cow<'a, str>>, icon: impl View<M> + 'static) -> Self
```

The icon takes the size it measures, a third of a line from the title, both
centred on one line. An icon of the app's chrome is a square one line tall.
A view is taken as it measures, so one that measures nothing still keeps the
gap; `Label::image` drops it for a bitmap its bytes do not cover.

```rust
use xpui::{Label, LabelStyle, Text};

# xpui::testing::install();
# let _: Label<()> =
Label::with_icon("Library", Text::new("#"));
# let _: Label<()> =
Label::with_icon("Library", Text::new("#")).style(LabelStyle::Vertical);
```

#### `Label::new`

`icon` beside `title`.

```text
pub fn new(icon: impl Into<IconRef>, title: impl Into<Cow<'a, str>>) -> Self
```


#### `Label::image`

`image` beside `title`: an app's own bitmap as the icon.

```text
pub fn image(image: Image, title: impl Into<Cow<'a, str>>) -> Self
```

#### `Label::style`

Shows the parts `style` names.

```text
pub fn style(self, style: LabelStyle) -> Self
```

#### `LabelStyle`

Which parts of a [`Label`](#label) show, and how they sit.

```text
pub enum LabelStyle
```

| | |
|---|---|
| `LabelStyle::TitleAndIcon` | The icon, then the title beside it. |
| `LabelStyle::IconOnly` | The icon alone. |
| `LabelStyle::TitleOnly` | The title alone. |
| `LabelStyle::Vertical` | The icon over the title, centred: a tab, a toolbar item. |

## `BackButton`

The arrow back and a bold title, as one tap target as tall as the bar.

```text
pub struct BackButton<'a, M>
```

#### `BackButton::new`

The way back, titled `title`.

```text
pub fn new(title: impl Into<Cow<'a, str>>) -> Self
```

#### `BackButton::on_tap`

Sends `message` when tapped, rather than acting as the Back key.

```text
pub fn on_tap(self, message: M) -> Self
```

It is still no focus stop, on any board: the keys reach it through Back, which
sends what the screen's `on_key` gives for `Key::Back`, so a screen that
wants the two alike gives it `message` there.

## `Badge`

A short label on a rounded plaque, its state shown by the plaque itself rather than described in a sentence: a row's clue, a count, a tag.

A to-do or wrong badge paints paper inside its outline: it is opaque, never see-through, over whatever lies under it.

```text
pub struct Badge<'a>
```

#### `Badge::new`

A badge showing `text`, to do.

```text
pub fn new(text: impl Into<Cow<'a, str>>) -> Self
```

#### `Badge::font`

Sets its text in `font`, bold: the small face (`Font::ui_small()`) for clues beside cells too small for a badge in the body's.

```text
pub fn font(self, font: Font) -> Self
```

#### `Badge::state`

Shows `state`.

```text
pub fn state(self, state: BadgeState) -> Self
```

#### `BadgeState`

What a [`Badge`](#badge) says about the thing it labels.

```text
pub enum BadgeState
```

| | |
|---|---|
| `BadgeState::Todo` | Still to do: an outlined plaque. |
| `BadgeState::Done` | Done: a solid plaque with light text. |
| `BadgeState::Wrong` | Wrong, or over: an outlined plaque with a wide grey border, its text on paper so it stays legible on a 1-bit panel. |

## `TagList`

Short labels in outlined capsules, as many to a line as fit and the rest on the lines below: a book's categories, a recipe's diets.

Shown only, unless `on_tag_tap` makes the tags controls; then a tag it has no message for is its words alone, without the outline. The outline is 1 pixel, lighter than a button's. A capsule is never split across lines; one wider than the line ends in an ellipsis. Nothing at all when there are no tags.

```text
pub struct TagList<I, A = ()>
```

#### `TagList::new`

Shows each of `tags`, in order, read again on every pass rather than copied: a slice, an array, or the parts of a string split apart.

```text
pub fn new(tags: I) -> Self
```

#### `TagList::on_tag_tap`

Makes each tag that `action` has a message for, by its place in the list, a control: focus walks them line by line, and a tap or Confirm sends it. A tag it has none for stays a label, which focus passes by. A screen opens on its first other control when it has one, not on a tag. A finger reaches a tag from the theme's minimum touch target round it, as it does any control that asks.

```text
pub fn on_tag_tap<M, F>(self, action: F) -> TagList<I, F>
where
    F: Fn(usize) -> Option<M>,
```

#### `TagList::selected`

Shows the tags whose bits are set in `set` (the first tag's is `1`) as on, solid with light words, and the rest as they were: a row of filter chips. Tags past the 64th are never on.

```text
pub fn selected(self, set: u64) -> Self
```
