# Buttons

The controls a screen is built from: a capsule button, an icon with a title,
the way back, and a badge. Each is drawn from the shared shapes and text, so
every backend draws the same thing. The ones that act, a push button and the
way back, are as tall as the bar, so a finger can find them; a label and a
badge are as tall as what they show.

## Topics

| | |
|---|---|
| [`PushButton`](#pushbutton) | A button: a label in a capsule as tall as the screen's bar, that sends a message when tapped or confirmed. |
| [`Label`](#label) | An icon and a title, as one view. |
| [`BackButton`](#backbutton) | The arrow back and a bold title, as one tap target as tall as the bar. |
| [`Badge`](#badge) | A short label on a rounded plaque, its state shown by the plaque itself rather than described in a sentence: a row's clue, a count, a tag. |

## `PushButton`

A button: a label in a capsule as tall as the screen's bar, that sends a message when tapped or confirmed.

```text
pub struct PushButton<'a, M>
```

#### `PushButton::new`

A button titled `title` that sends `message`.

```text
pub fn new(title: impl Into<String>, message: M) -> Self
```

#### `PushButton::label`

A button showing `view` rather than a title, that sends `message`.

```text
pub fn label(view: impl Element<M> + 'a, message: M) -> Self where M: 'static,
```

#### `PushButton::style`

Draws it in `style`.

```text
pub fn style(self, style: ButtonStyle) -> Self
```

#### `ButtonStyle`

How a [`PushButton`](#pushbutton) is drawn.

```text
pub enum ButtonStyle
```

| | |
|---|---|
| `ButtonStyle::Plain` | Its label alone: for a secondary action set among others. |
| `ButtonStyle::Bordered` | A 2-pixel capsule outline: every action but the one next step. |
| `ButtonStyle::Prominent` | A solid capsule with light text: the screen's one next step. |

## `Label`

An icon and a title, as one view.

```text
pub struct Label<M>
```

#### `Label::new`

`icon` beside `title`.

```text
pub fn new(icon: impl Into<IconRef>, title: impl Into<String>) -> Self
```


#### `Label::image`

`image` beside `title`: an app's own bitmap as the icon.

```text
pub fn image(image: Image, title: impl Into<String>) -> Self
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
pub struct BackButton<M>
```

#### `BackButton::new`

The way back, titled `title`.

```text
pub fn new(title: impl Into<String>) -> Self
```

#### `BackButton::on_tap`

Sends `message` when tapped, rather than acting as the Back key.

```text
pub fn on_tap(self, message: M) -> Self
```

## `Badge`

A short label on a rounded plaque, its state shown by the plaque itself rather than described in a sentence: a row's clue, a count, a tag.

A to-do or wrong badge paints paper inside its outline: it is opaque, never see-through, over whatever lies under it.

```text
pub struct Badge<M>
```

#### `Badge::new`

A badge showing `text`, to do.

```text
pub fn new(text: impl Into<String>) -> Self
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
