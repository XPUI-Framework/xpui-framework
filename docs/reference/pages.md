# Pages

Views a whole screen is made of: a bar of destinations along the bottom,
content cut into pages that fit, the empty and loading states, and the status
line. A screen pages with [`Paging`](#paging), which it keeps in its state, so
it never works out how many rows fit.

## Topics

| | |
|---|---|
| [`TabBar`](#tabbar) | A row of destinations, one cell each: an icon over a small title. |
| [`PagedView`](#pagedview) | A column of views cut into pages that fit, one page at a time: books on a shelf, statistics, a log. |
| [`Paging`](#paging) | Which page is showing, shared between a screen and its [`PagedView`]. |
| [`ContentUnavailable`](#contentunavailable) | The empty state: an icon, a bold title, a sentence saying why, and the one thing to do about it. "No Books", "Copy books to the card to read them here.", Open Files. |
| [`LoadingView`](#loadingview) | A message centred in the space it is offered, while something slow runs: "Making a puzzle…". Shown by [`App::splash`](crate::App::splash) before the first screen exists. |
| [`StatusText`](#statustext) | A status line: "9:41 AM  87%", from whichever of the time and the charge the caller has, with anything else between them. |
| [`ClockFormat`](#clockformat) | How a clock shows the hour: the reader's choice, which the app passes in. |

## `TabBar`

A row of destinations, one cell each: a `Label`, its icon over its title.

```text
pub struct TabBar<'a, M>
```

While a cell holds the focus, the hint bar names the two keys that walk the
cells Left and Right, in the host's words, where a list's say Up and Down; see
[`NavigationScreen`](navigation.md#navigationscreen).

#### `TabBar::new`

A cell for each of `items`, with cell `selected` marked as showing.

```text
pub fn new(items: impl IntoIterator<Item = Label<'a, M>>, selected: Option<usize>) -> Self where M: 'static,
```



#### `TabBar::on_select`

Sends `on_select(index)` for a tap on, or Confirm in, cell `index`.

```text
pub fn on_select(mut self, on_select: fn(usize) -> M) -> Self
```

#### `TabBar::on_touch`

Sends `on_touch(index)` for cell `index`: [`on_select`](#tabbaron_select), under its old name.

```text
pub fn on_touch(self, on_touch: fn(usize) -> M) -> Self
```

**Deprecated: use `on_select`.** A tap selects, then acts, on
every board, and the keys reach every cell, so the two are one.


## `PagedView`

A column of views cut into pages that fit, one page at a time: books on a shelf, statistics, a log.

```text
pub struct PagedView<'a, M>
```

Pages break between views, wherever the next one would not fit, so a screen
never computes how many fit. With more than one page and `turns` giving the
messages, it ends in two arrow buttons, and a vertical swipe anywhere on the
screen sends the same messages: on, the way the host moves a selection on; at
either end, nothing, rather than moving the focus. Both buttons are there on every page, the way
on first in the focus order; at the first or last page the one that cannot turn
is drawn without its capsule. It says no words of its own: the page number,
"2/5", goes in the bar when the screen hands
[`NavigationScreen::paging`](navigation.md#navigationscreenpaging) the same
`Paging`.

#### `PagedView::new`

`items`, `spacing` apart, on the page `paging` says.

```text
pub fn new<V: View<M> + 'a>(paging: Paging, spacing: i32, items: impl IntoIterator<Item = V>) -> Self
```

#### `PagedView::turns`

Arrow buttons sending `previous` and `next`, and the swipes down and up that send them too.

```text
pub fn turns(mut self, previous: M, next: M) -> Self
```

## `Paging`

Which page is showing, shared between a screen and its [`PagedView`].

```text
pub struct Paging(Rc<Cell<(usize, usize)>>)
```

#### `Paging::new`

The first page, of one.

```text
pub fn new() -> Self
```

#### `Paging::page`

The page showing, from 0.

```text
pub fn page(&self) -> usize
```

#### `Paging::count`

How many pages there were when the view last measured; 1 before.

```text
pub fn count(&self) -> usize
```

#### `Paging::next`

Turns to the next page, returning whether there was one.

```text
pub fn next(&self) -> bool
```

#### `Paging::previous`

Turns back a page, returning whether there was one.

```text
pub fn previous(&self) -> bool
```

#### `Paging::reset`

Back to the first page.

```text
pub fn reset(&self)
```

## `ContentUnavailable`

The empty state: an icon, a bold title, a message saying why, and the one thing to do about it. "No Books", "Copy books to the card to read them here.", Open Files.

```text
pub struct ContentUnavailable<'a, M>
```

#### `ContentUnavailable::new`

An empty state titled `title`, saying `message` under it: wrapped, centred, and left out when empty.

```text
pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self
```

#### `ContentUnavailable::icon`

`icon` above the title.

```text
pub fn icon(mut self, icon: impl Into<IconRef>) -> Self
```


#### `ContentUnavailable::action`

The one thing to do about it, under the rest.

```text
pub fn action(self, button: Button<'a, M>) -> Self where M: Clone + 'static,
```

## `LoadingView`

A message centred in the space it is offered, while something slow runs: "Making a puzzle…". Shown with `App::splash` before the first screen exists.

```text
pub struct LoadingView<'a>
```

#### `LoadingView::new`

A loading view saying `message`.

```text
pub fn new(message: impl Into<Cow<'a, str>>) -> Self
```

## `StatusText`

A status line: "9:41 AM  87%", from whichever of the time and the charge the caller has, with anything else between them.

```text
pub struct StatusText<'a>
```

#### `StatusText::new`

A status line with nothing on it yet.

```text
pub fn new() -> Self
```

#### `StatusText::clock`

The time, `hour` from 0 to 23, shown as `format` says: the reader's choice, passed in by the app.

```text
pub fn clock(self, hour: u8, minute: u8, format: ClockFormat) -> Self
```

#### `StatusText::middle`

`text` between the time and the charge.

```text
pub fn middle(mut self, text: impl Into<Cow<'a, str>>) -> Self
```

#### `StatusText::battery`

The battery's charge, in percent.

```text
pub fn battery(mut self, percent: u8) -> Self
```

#### `StatusText::text`

The line, as it is drawn.

```text
pub fn text(&self) -> &str
```

## `ClockFormat`

How a clock shows the hour: the reader's choice, which the app passes in.

```text
pub enum ClockFormat
```

The framework has no default: whichever the reader picked, wherever the app
keeps that, is the one to use.

| Variant | Abstract |
|---|---|
| `ClockFormat::TwelveHour` | "9:41 PM": the hour from 1 to 12, then AM or PM. |
| `ClockFormat::TwentyFourHour` | "21:41": the hour from 00 to 23. |
