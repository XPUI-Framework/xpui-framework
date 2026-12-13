# Indicators

What a screen shows about progress without asking anything back. An indicator
takes no input and holds no state: the screen passes the numbers in every
frame, and the host's theme draws them, so a bar here matches the device's own.
A popup says what the device is busy with, over the screen, while work blocks
it.

![A Chapter 3 screen on the X3: the line Page 120 of 340 above a progress bar about a third full](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/indicators_overview.png)

## Topics

| | |
|---|---|
| [`Popup`](#popup) | A short message over the screen while work blocks it: "Downloading", "Opening Standard Ebooks". |
| [`ShownPopup`](#shownpopup) | A popup [`show`](#popupshow) put on the panel, until the screen paints again. |

## `Popup`

A short message over the screen while work blocks it: "Downloading", "Opening Standard Ebooks".

```text
pub struct Popup<'a, Progress = (), Cancel = ()>
```

A solid panel sized to its one line, in light text, with a rim of paper round
it, as an e-reader's own popup looks. By default it is
centred across the screen, its top 16.5 % of the way down, and never over the
bar. A message wider than the content is cut with "…". It takes no input, a tap
going to what is under it, unless it offers a [`cancel`](#popupcancel) button.
The SwiftUI parallel is a `ProgressView("Downloading")`
in an overlay.

Two ways to put it up. [`show`](#popupshow) draws it at once over what the
panel shows, before `update` blocks, and the screen painted after `update`
clears it. [`NavigationScreen::popup`](navigation.md#navigationscreenpopup)
draws it as part of the screen while the screen's state says so, as a download
followed from `tick` does.

| Builder | Sets | When not called |
|---|---|---|
| [`align`](#popupalign) | where it sits in the content | centred, its top 16.5 % of the way down |
| [`progress`](#popupprogress) | a bar under the message, filled to a percentage | no bar, and none of its drawing linked |
| [`cancel`](#popupcancel) | a button under the message that stops the work, and Back with it | no button, no input, and none of it linked |

**Example — a popup while the work blocks**

```rust
use xpui::Popup;

# xpui::testing::install();
# fn open_catalog() {}
let popup = Popup::new("Opening Standard Ebooks").show();
open_catalog(); // the work that blocks, with the popup on the panel
popup.hide();
```

### Creating a popup

#### `Popup::new`

A popup saying `message`, on one line.

```text
pub fn new(message: impl Into<Cow<'a, str>>) -> Self
```

| Parameter | Meaning |
|---|---|
| `message` | A `&str` or a `String`: what the device is busy with, in a few words. |

### Placing it

#### `Popup::align`

Where it sits in the screen's content, as an overlay's [`align`](crate::Overlay::align): [`Alignment2D::CENTER`] in the middle, [`Alignment2D::BOTTOM`] at the foot.

```text
pub fn align(self, alignment: Alignment2D) -> Self
```

[`Alignment2D::TOP`](stacks.md#alignment2d), the default, puts its top where
an e-reader's own popup goes, 16.5 % of the way down the screen, or lower when the bar
reaches further: always in the content, under the bar's rule. Across, it
follows `alignment` too.

```rust
use xpui::{Alignment2D, Popup};

# xpui::testing::install();
Popup::new("Saving").align(Alignment2D::CENTER).show().hide();
```

### A bar

#### `Popup::progress`

A bar under the message, `percent` of it filled: as SwiftUI's `ProgressView(value:)`, in the popup's margin.

```text
pub fn progress(self, percent: u32) -> Popup<'a, u32, Cancel>
```

| Parameter | Meaning |
|---|---|
| `percent` | How much is done, 0 to 100. Past 100 the bar is full. |

As wide as the message, 4 pixels tall, in paper on the panel's ink, in the
margin under it: its whole track outlined a pixel wide, then the share filled,
so an empty bar still shows where it runs. A popup without it links none of the
bar's drawing, and its [`ShownPopup`](#shownpopup) keeps only where it sits.

```rust
use xpui::Popup;

# xpui::testing::install();
let mut popup = Popup::new("Downloading").progress(0).show();
popup.progress(42); // the popup alone drawn again, and refreshed
popup.hide();
```

### A way to stop the work

#### `Popup::cancel`

A button under the message saying `label`, that sends `message`: a way to stop the work, as an alert's `Button(role: .cancel)` in SwiftUI. Back sends it too.

```text
pub fn cancel<M>(self, label: impl Into<Cow<'a, str>>, message: M) -> Popup<'a, Progress, Cancelling<'a, M>>
```

| Parameter | Meaning |
|---|---|
| `label` | A `&str` or a `String`: the button's words, "Cancel". |
| `message` | What the button and Back send. |

The popup then takes the screen's input while it is up, as a dialog does: a
capsule as tall as any button, centred under the message and its bar, in paper
with its label in ink. It holds the focus, marked in the highlight whatever the
app's [selection style](modifiers.md#selectionstyle), as a ring would not show
on the panel's ink. Back sends `message` too; a tap outside the button does
nothing, so a stray one never stops the work, and nothing behind the popup can
be reached. It is for a popup the screen's state puts up,
through [`NavigationScreen::popup`](navigation.md#navigationscreenpopup): one
that [`show`](#popupshow) draws cannot have it, as nothing reads input while
`update` blocks. A popup without it links none of it.

```rust
use xpui::Popup;

# #[derive(Clone)]
# enum Msg { Stop }
# xpui::testing::install();
let popup = Popup::new("Downloading").progress(42).cancel("Cancel", Msg::Stop);
# let _ = popup;
```

### Showing it

#### `Popup::show`

Draws it now, over what the panel shows, and hands it to the panel before the work that follows blocks.

```text
pub fn show(self) -> ShownPopup<'a, Progress>
```

Call it in `update`, just before the work. The screen paints again once
`update` returns, which clears it, so nothing is left behind whether or not
[`hide`](#shownpopuphide) is called; dropping what it returns asks for that
repaint too. Without a bar, what it returns keeps only where the popup sits:
its message is let go before the work.

A popup shown while another is still on the panel, with no paint between,
papers over the first's panel, rim and all, before it draws: "Opening
Feedbooks" after "Connecting to Wi-Fi" leaves nothing of the wider one.

It reaches the panel through
[`host::Surface::refresh`](canvas-and-chrome.md#hostsurfacerefresh). A
`dsn test` walk sees it as a frame of its own, checked by the rules every frame
keeps; the walk's golden is its last frame, after the popup is gone.

## `ShownPopup`

A popup [`show`](#popupshow) put on the panel, until the screen paints again.

```text
pub struct ShownPopup<'a, Progress: Bar = ()>(Progress::Kept<'a>)
```

Keep it while the work runs: it is `#[must_use]`. Dropping it, or calling
[`hide`](#shownpopuphide), asks for the repaint that takes the popup away.

#### `ShownPopup::hide`

Takes the popup down: the screen paints again, without it, once `update` returns.

```text
pub fn hide(self)
```

#### `ShownPopup::message`

Says `message` instead, where it is: the popup alone is put up again, over the one before, and handed to the panel while the work goes on.

```text
pub fn message(&mut self, message: impl Into<Cow<'a, str>>)
```

For work that reports how it is going in words, one blocking step after
another. Work that a screen can take one step a frame is better as the
screen's state, read by its body. The popup keeps its alignment and, with a
bar, its share; the panel it covered is papered over first, so a shorter
message leaves nothing of a longer one.

```rust
use xpui::Popup;
# xpui::testing::install();
# fn join_network() {}
# fn download() {}
let mut shown = Popup::new("Joining Wi-Fi").show();
join_network();
shown.message("Downloading");
download();
shown.hide();
```

#### `ShownPopup::progress`

Fills `percent` of the bar: the popup alone is drawn again, where it is, and handed to the panel, while the work goes on.

```text
pub fn progress(&mut self, percent: u32)
```

Only a popup shown with a [`progress`](#popupprogress) bar has it.

**See also:** [`ProgressView`](values.md#progressview), [`NavigationScreen::popup`](navigation.md#navigationscreenpopup)
