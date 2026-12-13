# Navigation

How a screen opens another and closes itself, and the two roots that give a
screen its header and its button hints. A screen never touches a stack. It asks,
from `update`, and whoever owns the stack acts once the frame is over.

![A screen root: the title band reading Storage, two lines of content, and the button hints along the bottom](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/navigation_screen.png)

## Topics

| | |
|---|---|
| [`present`](#present) | Pushes `screen` on top of the current one. |
| [`dismiss`](#dismiss) | Pops the current screen. |
| [`NavigationScreen`](#navigationscreen) | The root view for a screen pushed onto the activity stack. |
| [`OverlayPanel`](#overlaypanel) | The root view for a panel that drops over whatever is already on screen. |
| [`Hint`](#hint) | One button-hint slot. |
| [`HintWord`](#hintword) | Which of a host's own words a hint slot is asking for. |
| [`HintMode`](#hintmode) | When a `NavigationScreen`'s hint, the bottom line under its content, shows. |
| [`Navigator`](#navigator) | The navigation a screen sits inside. |

## A walkthrough: opening a second screen

A list of Wi-Fi networks where selecting one opens a screen about that network,
and Back returns to the list. Three things do all the work: each row carries its
index as its message, `update` calls [`present`](#present), and Back is left to
the runtime. [A second screen](../a-second-screen.md) builds the same shape a
step at a time.

![The Wi-Fi screen: three networks, Home reading Connected, Office reading Saved with the focus marker on it, and Library reading Not saved](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/navigation_walkthrough_list.png)

```rust
use xpui::{App, Key, List, ListRow, NavigationScreen, Screen, View, present, testing};
use xpui::testing::Node;

/// Each network's name, and what the list says about it.
const NETWORKS: [(&str, &str); 3] = [("Home", "Connected"), ("Office", "Saved"), ("Library", "Not saved")];

struct Networks;

impl Screen for Networks {
    type Message = usize; // the index of the row selected

    fn body(&self) -> impl View<usize> {
        NavigationScreen::new(List::new().extend(NETWORKS.iter().enumerate().map(
            |(index, (name, status))| ListRow::new(*name).value(*status).on_tap(index),
        )))
    }

    fn update(&mut self, index: usize) {
        present(Network { index });
    }

    fn title(&self) -> Option<&'static str> {
        Some("Wi-Fi")
    }
}

struct Network {
    index: usize,
}

impl Screen for Network {
    type Message = ();

    fn body(&self) -> impl View<()> {
        let (_, status) = NETWORKS[self.index];
        NavigationScreen::new(
            List::new()
                .push(ListRow::new("Status").value(status))
                .push(ListRow::new("Security").value("WPA2")),
        )
    }

    fn update(&mut self, _message: ()) {}

    fn title(&self) -> Option<&'static str> {
        Some(NETWORKS[self.index].0)
    }
}

testing::install();
let mut app = App::new(Networks);
app.render();
assert_eq!(app.depth(), 1);

// Down moves the focus from Home to Office.
testing::press(Key::Down);
app.tick();
app.render_if_dirty();

// Confirm sends Office's message, and the push lands once the frame is over.
testing::press(Key::Confirm);
app.tick();
assert_eq!(app.depth(), 2);
testing::reset();
app.render_if_dirty();
assert_eq!(testing::drawn_text()[0].2, "Office", "the pushed screen's bar");

// Back, which the screen does not claim, finishes it.
testing::press(Key::Back);
app.tick();
assert_eq!(app.depth(), 1);
testing::reset();
app.render_if_dirty();
assert_eq!(testing::drawn_lists(), [(3, 1)], "the list again, focus still on Office");
```

![The Office screen opened from the list: the title band reads Office, over two read-outs, Status reading Saved and Security reading WPA2](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/navigation_walkthrough_detail.png)

| Frame | Input | What happens | Depth |
|---|---|---|---|
| 1 | Down | The runtime moves the focus from Home to Office and asks for a repaint. | 1 |
| 2 | Confirm | Office's row sends `1`, `update` presents a `Network`, and `App::tick` pushes it after the frame. | 2 |
| 3 | Back | `Network` does not claim the key, so the runtime finishes the screen and `App::tick` pops it. | 1 |

The list keeps its runtime while it is covered, so the focus is where the user
left it. The detail screen is built afresh on each selection: its `index` is the
only state it holds, and its title comes from a `'static` table because a
[`Screen::title`](screens.md#screentitle) must outlive the frame. A title worked
out at run time goes to [`NavigationScreen::title`](#navigationscreentitle)
instead.

## Who owns the stack

Which screen is on top is a different question from what paints the pixels, so
it is answered by a trait of its own, [`Navigator`](#navigator), installed apart
from the host.

| The stack lives in | `Navigator` is |
|---|---|
| a C++ firmware with its own activity manager | a call across the FFI |
| a [Rust](https://rust-lang.org/) binary, a simulator, an example | `App`, which installs itself |
| nowhere — a single screen with no Back | not installed, and Back does nothing |

A screen reaches it through two free functions, [`present`](#present) and
[`dismiss`](#dismiss), and calls them from `update`.

## `present`

Pushes `screen` on top of the current one.

```text
pub fn present<S: Screen + 'static>(screen: S) -> bool
```

| Parameter | Meaning |
|---|---|
| `screen` | Any `Screen`, taken by value. The stack owns it from here. |

Returns `true` when the navigator took the screen, and `false` when the host's
navigation is not the framework's to drive. It can refuse because the host has
one screen and nowhere to put another, or because a push is already queued for
this frame. A refused screen is dropped, having gone nowhere.

The push happens after the frame that asked for it, never during it: the screen
asking is still running.

**Example — opening a detail screen**

```rust
use xpui::{NavigationScreen, Screen, Text, View, dismiss, present, vstack};

struct Details;

impl Screen for Details {
    type Message = ();
    fn body(&self) -> impl View<()> {
        NavigationScreen::new(vstack![0; Text::new("Details")])
    }
    fn update(&mut self, _message: ()) {}
    fn title(&self) -> Option<&'static str> {
        Some("Details")
    }
}

#[derive(Clone, Copy)]
enum Msg { Open, Done }

struct Summary;

impl Screen for Summary {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        NavigationScreen::new(vstack![0; Text::new("Summary")])
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Open => {
                present(Details);
            }
            Msg::Done => dismiss(),
        }
    }

    fn title(&self) -> Option<&'static str> {
        Some("Summary")
    }
}
```

## `dismiss`

Pops the current screen.

```text
pub fn dismiss()
```

A screen rarely needs this for Back: Back that no screen claims already
finishes the screen, unless a dialog is open, when it dismisses the dialog
instead. Call it when something else means "done": a Save, a
confirmed dialog. When the last screen finishes, `App::is_running` returns
`false` and the host's loop ends.

With no navigator installed it does nothing, and a debug build says so.

## `NavigationScreen`

The root view for a screen pushed onto the activity stack.

```text
pub struct NavigationScreen<'a, M>
```

The backend draws the title band and the button hints, and lays the content out
in the band between them. Using this rather than painting a whole screen is what
keeps a screen looking like every other screen on the device, and following the
user's theme and button remapping.

| Builder | Sets | When not called |
|---|---|---|
| [`title`](#navigationscreentitle) | the header's text | the screen's own `Screen::title` |
| [`button_hints`](#navigationscreenbutton_hints) | the four button hints | `Hint::Standard` in all four |
| [`cover`](#navigationscreencover) · [`cover_if`](#navigationscreencover_if) | a view over the whole screen | nothing over the screen |
| [`popup`](#navigationscreenpopup) | a [`Popup`](indicators.md#popup) over the screen, in the cover's place | the cover, or nothing |

> [!WARNING]
> A screen whose `Screen::title` is `None`, under a `NavigationScreen` given no
> title, draws an **empty header band**, because that is what was asked for.
> Give a title in one place or the other.

**The runtime takes over two hints while a value control is in play**, and a
screen cannot prevent it. With the focus on something that can be opened,
Confirm reads the host's word for Edit. While it is open, Confirm reads Done and
Back reads Cancel. A screen that set `Hint::text("Quit")` over Back sees Cancel
there for as long as the edit lasts: a hint naming what a key *used* to do is
worse than one the screen did not choose.

**Previous and Next follow the way the focus walks.** When the control the
keys would reach next, or the one they would reach going back, sits beside
the focused one (a [`TabBar`](pages.md#tabbar)'s cells, two buttons in an
`HStack`, a dialog's pair of choices, a tag list's tags), Previous reads
the host's word for Left and Next its word for Right. Down a list they keep
their own words, and so they do while a value is open, which takes them over.
Only a slot the screen left `Hint::Standard` changes: a screen's own text
stands. This matches CrossPoint, whose tab rows label the same two keys Left
and Right and whose lists label them Up and Down.

```rust
use xpui::{Hint, NavigationScreen, Text, vstack};

# xpui::testing::install();
let screen: NavigationScreen<()> = NavigationScreen::new(vstack![20;
    Text::new("Free space"),
    Text::new("182 KB").bold(),
])
.title("Storage")
.button_hints(Hint::Standard, Hint::text("Save"), Hint::None, Hint::None);
```

### Creating a screen root

#### `NavigationScreen::new`

A page holding `content` between the header and the button hints.

```text
pub fn new(content: impl View<M> + 'a) -> Self
```

### Header and hints

#### `NavigationScreen::title`

Overrides the header title.

```text
pub fn title(self, title: impl Into<Cow<'a, str>>) -> Self
```

Prefer the screen's own title, which is already translated. This is for a title
worked out at run time, such as a file name, which `Screen::title` cannot return
because it must be `&'static str`.

#### `NavigationScreen::button_hints`

Sets the four hints, given by meaning rather than by screen position.

```text
pub fn button_hints(self, back: Hint, confirm: Hint, previous: Hint, next: Hint) -> Self
```

![The hint bar with Back, Save, and two blank slots](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/navigation_hints.png)

| Parameter | The slot for |
|---|---|
| `back` | leaving the screen |
| `confirm` | acting on what has focus |
| `previous` | moving back through the content |
| `next` | moving forward through it |

The host puts each slot over the key the user has mapped to it, so a screen
never names a position. Blanking three of the four leaves a device without a
touch panel showing no sign that its other buttons do anything, which is why the
default names all four.

### The bar, the toolbar and the footer

A root screen's bar is its bold title and an optional detail; a screen the
[`Navigator`](#navigator) can go back from leads with the back arrow and its
title, and a rule under the bar instead. A tap on the arrow or the title acts
as the Back key, `Screen::on_key` hearing it first, and on a
board with a touchscreen so does one anywhere from the panel's top-left
corner across to the title's end and down to the rule.
It looks like a [`BackButton`](buttons.md#backbutton), which is the same
thing for a view of your own. The toolbar sits on the right of the
bar: at most three small glyphs, [`BarButton`](buttons.md#barbutton)s, `?`
last, never a title in a capsule, so the bar is never crowded and nothing in
it is dropped. A text action goes in the screen's body. Its buttons join the
focus order after the content and the footer. A dialog opened by the content leaves the bar's taps dead while it is
up.

Nothing touches the rule: it sits 2 px clear of where a toolbar button's
focus ring reaches, and the content under it starts low enough for a ring
round its first row to keep 2 px clear too, and a
[`ScrollView`](layout.md#scrollview) there draws that ring whole. Toolbar buttons are spaced so a
ring keeps the same distance from the next button. The footer, and so the hint, stands
the same distance above the line over the button hints.

```rust
# use xpui::{BarButton, NavigationScreen, Pen, Rect, Text};
# fn plus(_: &Pen, _: Rect) {}
# #[derive(Clone)]
# enum Msg { New, Help }
# xpui::testing::install();
# let _: NavigationScreen<Msg> =
NavigationScreen::new(Text::new("Shelf 3"))
    .detail("2 of 9")
    .toolbar([BarButton::new(plus, "New Shelf", Msg::New), BarButton::help(Msg::Help)])
    .hint("Tap a book to move it.")
# ;
```

#### `NavigationScreen::detail`

A regular line beside the title on a root screen: a count, a state.

```text
pub fn detail(self, detail: impl Into<Cow<'a, str>>) -> Self
```

#### `NavigationScreen::paging`

Shows the page `paging` is on, as "2/5", where the detail goes, on a pushed screen too; nothing while there is one page.

```text
pub fn paging(mut self, paging: Paging) -> Self
```

Pass the [`Paging`](pages.md#paging) the content's
[`PagedView`](pages.md#pagedview) shares: the bar reads it as it paints, after
the content is measured, so the count is this frame's. It stands in for any
[`detail`](#navigationscreendetail) set before it.

#### `NavigationScreen::back_button`

Shows the back button, or not, whatever the navigator says.

```text
pub fn back_button(self, shown: bool) -> Self
```

#### `NavigationScreen::bar_rule`

Draws the rule under the bar, or not. On by default, on every screen: on a 1-bit panel a title with nothing under it does not read as a title. Off, the content starts a control's spacing below the bar.

```text
pub fn bar_rule(self, shown: bool) -> Self
```

#### `NavigationScreen::bar_title`

Shows the title in the bar, or not. On by default. Off, the bar keeps the rest (the way back, the rule, the toolbar) and the detail, or the page, stands where the title would: a launcher's bar, say, that shows only the time.

```text
pub fn bar_title(self, shown: bool) -> Self
```

The screen keeps its [`title`](screens.md#screentitle) for a host that lists
screens, and a [`title`](#navigationscreentitle) given before or after this;
only the bar leaves it out. With no title the detail starts where the title
would and has its room, gap included; on a pushed screen the way back is the
arrow alone. The bar reports `title=hidden` and an empty label, so a walk
checks it with `check bar is title=hidden`.

```rust
# use xpui::{NavigationScreen, Text};
# xpui::testing::install();
# let _: NavigationScreen<()> =
NavigationScreen::new(Text::new("Shelf"))
    .detail("4:00 PM  72%")
    .bar_title(false)
# ;
```

#### `NavigationScreen::toolbar`

Puts `buttons` on the right of the bar, in order: at most three [`BarButton`]s, small glyphs, with [`BarButton::help`] last.

```text
pub fn toolbar<const COUNT: usize>(self, buttons: [BarButton<'a, M>; COUNT]) -> Self where M: Clone,
```

It takes [`BarButton`](buttons.md#barbutton)s only: a `Button` there is
a type mismatch. A fourth button does not compile, with "a bar holds at most
three buttons: put the rest in the screen's body"; a `?` before another
button fails the app's tests. A button [`shown`](buttons.md#barbuttonshown)
`false` takes no room, and a long title is cut before any button is.

#### `NavigationScreen::footer`

`view` as the line under the content, centred, always shown, with any [`hint`](Self::hint) under it.

```text
pub fn footer(self, view: impl View<M> + 'a) -> Self
```

#### `NavigationScreen::content_size`

The size the content of a screen with the bar and its rule is given, as the screen will measure it: for content laid out before the screen is built, such as how many rows a page holds.

```text
pub fn content_size() -> Size
```

```rust
use xpui::{NavigationScreen, Size};

# xpui::testing::install();
// Rows 120 px tall, as many as fit, with no footer.
let room: Size = NavigationScreen::<()>::content_size();
let rows = (room.height / 120).max(1);
# assert!(rows >= 1);
```

#### `NavigationScreen::content_size_over`

[`content_size`](#navigationscreencontent_size) over `footer`, measured as the
screen will measure it, with no more room kept for the line than the footer's
own height: on a screen without a hint.

```text
pub fn content_size_over(footer: impl View<M>) -> Size
```

```rust
use xpui::prelude::*;
use xpui::{NavigationScreen, Size};

# xpui::testing::install();
let tabs = Text::new("Books   Stats").frame(NATURAL.height(75));
let room: Size = NavigationScreen::<()>::content_size_over(tabs);
assert!(room.height < NavigationScreen::<()>::content_size().height);
```

#### `NavigationScreen::hint`

The most useful next thing to do, as the bottom line, under the content and any [`footer`](Self::footer): centred text, small unless [`hint_font`](Self::hint_font) says otherwise, shown as [`hint_mode`](Self::hint_mode) says.

```text
pub fn hint(self, text: impl Into<Cow<'a, str>>) -> Self
```

The hint, its font and its mode can be given in any order, and again: the
last of each counts, so a `body` can switch them with the screen's state.

#### `NavigationScreen::hint_font`

The hint in `font`, for a screen where the small face gets lost: [`Font::ui`] or [`Font::title`].

```text
pub fn hint_font(self, font: Font) -> Self
```

The content gives the bigger line its room.

#### `NavigationScreen::hint_mode`

When the hint shows: always unless this says otherwise. A [`footer`](Self::footer) always shows.

```text
pub fn hint_mode(self, mode: HintMode) -> Self
```

Each screen says its own: nothing app-wide decides it. With
[`HintMode::AfterStrayTap`](#hintmode) the line is kept free and the hint
appears after a tap that lands on nothing, until the next tap, key or swipe
that does something; on a device without a touchscreen it shows always.
With `HintMode::Hidden` no line is kept at all. A hint waiting for a stray
tap reports kind `hint` with `mode=after-stray-tap` and `shown=yes|no`; a
hint that always shows is a text like any other, as before.

A tap on nothing and [`Screen::on_background_tap`](screens.md#screenon_background_tap)
are not two ways to one thing. `on_background_tap` is for a screen that
does something with such a tap: closes a panel, moves a cursor. The hint
after a stray tap is for one that does nothing with it and only answers a
reader who seems lost; it is shown only when `on_background_tap` declines.

```rust
# use xpui::{Font, HintMode, NavigationScreen, Text};
# xpui::testing::install();
# let _: NavigationScreen<()> =
NavigationScreen::new(Text::new("Recents"))
    .hint("Tap a book to open it.")
    .hint_font(Font::ui())
    .hint_mode(HintMode::AfterStrayTap)
# ;
```

#### `NavigationScreen::keep_button_room`

Keeps a button's room for the [`footer`](Self::footer), above the hint, whether one is given or not, so a footer that comes and goes as the state changes moves nothing.

```text
pub fn keep_button_room(mut self) -> Self
```

A game that shows a Next Level button once solved calls it in every
state: the content is measured into the same room, so a board as large as
the height allows keeps its size and place when the button comes. The
hint stays on the bottom line, where it would be without it.

```rust
# use xpui::{NavigationScreen, Button, Text};
# xpui::testing::install();
# let solved = false;
let screen: NavigationScreen<u8> =
    NavigationScreen::new(Text::new("Board")).hint("Turn every square white.");
let _ = if solved {
    screen.footer(Button::new("Next Level", 1))
} else {
    screen
}
.keep_button_room();
```

### Covers

#### `NavigationScreen::cover`

`view` over the whole screen, bar, content and hints alike: a dialog, typically.

```text
pub fn cover(self, view: impl View<M> + 'a) -> Self
```

The cover is measured against the whole panel rather than the content band,
drawn last, and sits outside any `ScrollView`, so it is neither clipped nor
scrolled away. It is also declared last, which is what lets a dialog that
captures input discard every touch target the content declared.

| | `cover` | [`Modifiers::overlay`](modifiers.md#modifiersoverlay) |
|---|---|---|
| Lays its view over | the whole screen: bar, content and hints | one view |
| Offered | the whole panel | the size of the view under it |
| Scrolls with the content | no | yes, if that view scrolls |
| Input underneath | dead while a capturing dialog is up | goes to the overlay first, then the view |
| For | dialogs, pickers, a confirmation | a badge on an icon, a figure on a ring |

#### `NavigationScreen::cover_if`

[`cover`](#navigationscreencover), only when `when` holds.

```text
pub fn cover_if(self, when: bool, view: impl View<M> + 'a) -> Self
```

Saves a screen an `if` in `body`, where both branches would otherwise have to
name the same type.

#### `NavigationScreen::popup`

Draws `popup` over the screen while it is `Some`: a short message the screen's state puts up, as SwiftUI's `.sheet(item:)` takes an optional.

```text
pub fn popup<Progress, Stop>(self, popup: Option<Popup<'a, Progress, Stop>>) -> Self
where
    Progress: Bar + 'a,
    Stop: Cancel<M> + 'a,
```

| Parameter | Meaning |
|---|---|
| `popup` | The popup, or `None` for none: built in `body` from the screen's state, so it shows for as long as the state says. |

It takes the [`cover`](#navigationscreencover)'s place while it shows, and input
only for a [`cancel`](indicators.md#popupcancel) button: without one, a tap goes
to what is under it. `None` leaves the cover as it was. Each
frame paints the whole screen again, the popup with it, so a bar's share moves
with the state; for a popup drawn at once, before `update` blocks, see
[`Popup::show`](indicators.md#popupshow).

**Example — a download the screen follows from `tick`**

```rust
use xpui::{NavigationScreen, Popup, Screen, Text, View};

#[derive(Clone, Copy)]
enum Msg {
    Moved(u32),
}

struct Book {
    /// The share downloaded, while a download runs.
    coming: Option<u32>,
}

impl Screen for Book {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let popup = self.coming.map(|share| Popup::new("Downloading").progress(share));
        NavigationScreen::new(Text::new("Moby-Dick")).popup(popup)
    }

    fn update(&mut self, message: Msg) {
        let Msg::Moved(share) = message;
        self.coming = (share < 100).then_some(share);
    }
}

let mut book = Book { coming: Some(0) };
book.update(Msg::Moved(25));
assert_eq!(book.coming, Some(25));
```

**See also:** [`OverlayPanel`](#overlaypanel), [`Hint`](#hint)

## `OverlayPanel`

The root view for a panel that drops over whatever is already on screen.

```text
pub struct OverlayPanel<'a, M>
```

![A panel titled Frontlight, holding a Brightness slider at 40%, dropped over a settings list whose visible rows and hints are dimmed](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/navigation_overlay_panel.png)

Unlike [`NavigationScreen`](#navigationscreen), a panel leaves the panel
contents below it intact: the screen it opened over stays visible, and a tap
down there can close it. It sizes itself to its content, paints only its own
band, and rules its bottom edge. Its width is what it is offered, and its band
is never taller than that: content that does not fit runs off the bottom,
nothing scrolls it back, and a control down there still takes the key focus
with nothing of it showing, so keep a panel to what fits. The strip below
dismisses exactly where it shows; with no strip left, nothing does.

> [!IMPORTANT]
> The screen that uses one must return `true` from `Screen::is_overlay`, so the
> runtime does not clear the panel first. Otherwise there is nothing left to
> drop over.

| Builder | Sets | When not called |
|---|---|---|
| [`on_scrim_tap`](#overlaypanelon_scrim_tap) | the message a tap below the panel sends | a tap there does nothing |
| [`scrim`](#overlaypanelscrim) | how the screen below is painted | left exactly as it was |
| [`title`](#overlaypaneltitle) | the header's text | the screen's own title |

**Example — a frontlight drop-down**

```rust
use xpui::{OverlayPanel, Reading, Screen, Scrim, Slider, View, dismiss};

#[derive(Clone, Copy)]
enum Msg { Brightness(i32), Dismiss }

struct Frontlight {
    brightness: i32,
}

impl Screen for Frontlight {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        OverlayPanel::new(
            Slider::new(Reading { value: self.brightness, max: 100 })
                .on_change(Msg::Brightness)
                .title("Brightness")
                .readout("%"),
        )
        .scrim(Scrim::Dim)
        .on_scrim_tap(Msg::Dismiss)
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Brightness(value) => self.brightness = value.clamp(0, 100),
            Msg::Dismiss => dismiss(),
        }
    }

    fn is_overlay(&self) -> bool {
        true
    }

    // Without a title here or on the panel, its header band is empty.
    fn title(&self) -> Option<&'static str> {
        Some("Frontlight")
    }
}
```

### Creating a panel

#### `OverlayPanel::new`

A panel holding `content`, dropping down over the screen beneath.

```text
pub fn new(content: impl View<M> + 'a) -> Self
```

### Dismissing and dimming

#### `OverlayPanel::on_scrim_tap`

Dismisses on a tap below the panel, where the screen it dropped over is still showing — the drop-down equivalent of a modal scrim.

```text
pub fn on_scrim_tap(self, message: M) -> Self
```

The tap is an ordinary interaction, so the screen never compares a touch with
the panel's height. The dimming and the tap target come from the same
rectangle: the region that looks tappable is the region that is.

#### `OverlayPanel::scrim`

Dims the screen showing below the panel, so the panel reads as the foreground without its context being repainted or hidden.

```text
pub fn scrim(self, scrim: Scrim) -> Self
```

| Parameter | Meaning |
|---|---|
| `scrim` | `Scrim::Dim` darkens what is below, leaving about half its pixels so it stays legible. `Scrim::None`, the default, leaves it as it was. |

### Header

#### `OverlayPanel::title`

Overrides the header title.

```text
pub fn title(self, title: impl Into<Cow<'a, str>>) -> Self
```

Prefer the activity's own, already translated, title.

**See also:** [`NavigationScreen`](#navigationscreen)

## `Hint`

One button-hint slot.

```text
pub enum Hint
```

What a screen puts over one of the four keys. `Hint::Standard` is the default.

| Variant | |
|---|---|
| `Hint::Standard` | The host's own translated label for this slot. |
| `Hint::None` | Leave the slot blank. |
| `Hint::Text` | A label this screen supplies. |
| `Hint::Edit` | The host's word for opening a value control. |
| `Hint::Done` | The host's word for keeping what a value now reads. |
| `Hint::Cancel` | The host's word for putting a value back. |
| `Hint::Left` | The host's word for the key that moves the focus left. |
| `Hint::Right` | The host's word for the key that moves the focus right. |

A screen writes the first three. The runtime writes `Edit`, `Done` and `Cancel`
while a value control is in play, and `Left` and `Right` over Previous and Next
while the focus walks a row; see [`NavigationScreen`](#navigationscreen). They
are words rather than strings because the framework does not know what
language its reader uses. The host answers with its own.

```rust
use xpui::Hint;

assert_eq!(Hint::text("Save").label(), Some("Save"));
assert_eq!(Hint::None.label(), Some(""));
assert_eq!(Hint::Standard.label(), None, "the host's own word, not a string");
```

### Creating a hint

#### `Hint::text`

A label this screen supplies.

```text
pub fn text(label: impl Into<String>) -> Self
```

### Reading a hint

A backend reads a hint through these two; a screen has no need to.

#### `Hint::label`

What the host should draw: `None` means "a word of your own", and `word` says which.

```text
pub fn label(&self) -> Option<&str>
```

#### `Hint::word`

Which of the host's own words this slot wants, when `label` says it wants one.

```text
pub fn word(&self) -> HintWord
```

It crosses the C ABI as an integer beside the label pointer, so a host can
switch on it.

## `HintWord`

Which of a host's own words a hint slot is asking for.

```text
pub enum HintWord
```

The four standard labels are chosen by the key a slot sits over. The rest are
chosen by what the framework is *doing*, which no key implies. The type is
`#[repr(u8)]`: the numbers below are what a C host receives.

**More may come**: the type is `#[non_exhaustive]`, so a host's `match` ends in
an arm that draws the slot's standard label, the safe word for one it does not
know yet.

| Variant | |
|---|---|
| `HintWord::Standard` | Whatever this slot's key is normally called. |
| `HintWord::Edit` | "This control can be opened" — offered over Confirm when the keys are on a value the framework could take over. |
| `HintWord::Done` | "Keep what this now reads" — over Confirm while a value is open. |
| `HintWord::Cancel` | "Leave it as you found it" — over Back while a value is open, where Back would otherwise leave the screen. |
| `HintWord::Left` | "This key moves the focus left" — over Previous while the focus walks a row, such as a tab bar's cells, where Up would send a person looking for a row above. |
| `HintWord::Right` | "This key moves the focus right" — over Next while the focus walks a row. |

`Standard` is 0, `Edit` 1, `Done` 2, `Cancel` 3, `Left` 4 and `Right` 5.

## `HintMode`

When a [`NavigationScreen`]'s [`hint`](NavigationScreen::hint), the bottom line under its content, shows.

```text
pub enum HintMode
```

Set per screen with [`hint_mode`](#navigationscreenhint_mode), before or
after the hint: a root screen can go without a standing hint and still
answer a reader who taps and hits nothing. The runtime notices such a tap
through
[`testing::Interactions::watch_stray_taps`](interactions.md#testinginteractionswatch_stray_taps),
which any view can ask for, for its own screen only, only after the
screen's [`on_background_tap`](screens.md#screenon_background_tap) declined
it, and not while a dialog holds the input.

| Variant | |
|---|---|
| `HintMode::Always` | Always. The default. |
| `HintMode::AfterStrayTap` | Only after a tap that lands on nothing, until the next tap, key or swipe that does something. Its line is kept free meanwhile, so nothing moves when it comes and goes. On a device without a touchscreen, always. |
| `HintMode::Hidden` | Never, and no line is kept for it. |

## `Navigator`

The navigation a screen sits inside.

```text
pub trait Navigator: Sync
```

For a host, not a screen. `App` implements it for a Rust binary. A firmware with
its own activity stack implements it across its FFI, and installs it with
`host::install_navigator`. See [who owns the stack](#who-owns-the-stack).

### Required methods

#### `Navigator::screen_title`

This screen's own title, already translated.

```text
fn screen_title(&self) -> &'static str
```

`'static` on purpose. A navigator that returned a title borrowed from the top
screen would leave it dangling the moment `finish` dropped that screen. A
translation table on one side and a stored `&'static str` on the other both
satisfy it.

#### `Navigator::dismiss`

Pops this screen.

```text
fn dismiss(&self)
```

Called from inside a screen's own frame. An implementation that owns the stack
must **record** the request and act on it once the frame is over: popping here
would free the screen that is running.

#### `Navigator::can_go_back`

Whether there is a screen under this one to go back to.

```text
fn can_go_back(&self) -> bool
```

#### `Navigator::present`

Pushes a screen on top of this one.

```text
fn present(&self, screen: Box<dyn Driver>) -> Option<Box<dyn Driver>>
```

Returns `None` when the navigator took the screen, and `Some(screen)`, handing
it back, when it cannot. A stack outside Rust can take one: the screen crosses
as an opaque handle the host only ever hands back. The same rule as `finish`
applies: record the request, and act after the frame.
