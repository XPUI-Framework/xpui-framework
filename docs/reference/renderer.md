# Drawing and repainting

What a widget or a screen draws with, and when the panel is painted again: the
framebuffer, the header band and the button hints, the clock, and a repaint.
`Renderer` and `ScreenChrome` are façades of associated functions on zero-sized
types, and `millis` and `request_update` are free functions, so nothing threads
a host reference through every call.

[How a façade reaches the host](theme.md#how-a-façade-reaches-the-host) is how each of
these finds the installed host. [Writing a widget](../writing-a-widget.md)
builds a view that draws through `Renderer`. [The host guide](../host.md) is
the other side of these calls: the traits a backend implements to answer them,
listed on [the backend contract](backend-contract.md). This page is what each
piece does.

## Topics

| | |
|---|---|
| [`Renderer`](#renderer) | The framebuffer, as widgets reach for it. |
| [`describe!`](#describe) | Reports a component for tests. |
| [`Ink`](#ink) | What a shape is painted with. |
| [`Shape`](#shape) | The outline a filled or stroked region follows inside its rect. |
| [`ScreenChrome`](#screenchrome) | The screen's own furniture: header band and button hints. |
| [`millis`](#millis) | Milliseconds since boot. |
| [`request_update`](#request_update) | Asks for a repaint, which e-ink never does on its own. |
| [`host::set_network_activity`](#hostset_network_activity) | Says whether the network is in use, so XPUI shows a small sign in the bar while it is, as UIKit's network activity indicator. |

## `Renderer`

The framebuffer, as XPUI's primitives reach for it.

```text
pub struct Renderer
```

A thin façade over the installed [`Surface`](canvas-and-chrome.md#hostsurface), so a
widget writes `Renderer::fill_rect(..)` rather than plumbing a host reference
through every call. Each function forwards to the `Surface` method of the same
name, and the contract is the backend's: what follows is what a primitive can
rely on from any conforming backend.

**Drawing is the engine's.** The functions that draw or clip are public only
with the `engine` feature, for a primitive written outside XPUI; this
reference, built without it, lists what reads the panel. An application draws with a
[`Canvas`](shapes.md#canvas)'s [`Pen`](shapes.md#pen): shapes, lines and
pictures, and no text, which is a `Text` in the body.

| Primitive | Behaves |
|---|---|
| `draw_text` | `origin` is the text's **top-left** corner, not a baseline |
| `fill_rect` | `black: false` fills with background, which erases |
| `stroke_rect` | one pixel wide, inside the rect's bounds |
| `draw_line` | one pixel wide, both ends included |
| `fill_rect_dither` | clears, then a 50% checkerboard that reads as grey |
| `scrim` | adds ink on one parity only, so what is behind stays legible |
| `draw_image` | 1 bpp, row-major, MSB first, and **bit 0 is ink** |
| `draw_icon` | at the size `icon_size` answers, which is 0 for an icon the build lacks |

**Measure with the font, draw with the same font.** A widget that reserved
`Font::text_width` for a label and draws it with the same `Font`'s id and style
fills exactly what it reserved. See [`Font`](text.md#font).

**Example — a custom widget drawing through `Renderer`**

```rust
# #[cfg(feature = "engine")] {
use xpui::{Font, Point, Rect, Renderer, Size, Theme, ThemeMetric, View, testing};
use xpui::testing::Node;

/// A label in a one-pixel box, padded by the theme's small step.
struct Badge {
    label: &'static str,
    size: Size,
}

impl<M> Node<M> for Badge {
    fn measure(&mut self, _available: Size) {
        let font = Font::ui();
        let pad = Theme::metric(ThemeMetric::SpacingSmall);
        self.size = Size::new(
            font.text_width(self.label) + 2 * pad,
            font.line_height() + 2 * pad,
        );
    }

    fn size(&self) -> Size {
        self.size
    }

    fn render(&self, origin: Point) {
        // Always at `origin`: a parent decides where this goes.
        let font = Font::ui();
        let pad = Theme::metric(ThemeMetric::SpacingSmall);
        Renderer::stroke_rect(Rect { origin, size: self.size });
        Renderer::draw_text(origin.offset(pad, pad), self.label, font.id(), font.style());
    }
}

testing::install();
testing::reset();

let mut badge = Badge { label: "New", size: Size::ZERO };
Node::<()>::measure(&mut badge, Size::new(200, 100));
Node::<()>::render(&badge, Point::new(20, 30));

let pad = testing::SPACING_SMALL;
let rects = testing::drawn_rects();
assert_eq!((rects[0].0, rects[0].1), (20, 30));
let text = testing::drawn_text();
assert_eq!((text[0].0, text[0].1), (20 + pad, 30 + pad));
assert_eq!(text[0].2, "New");
# }
```

**Example — keeping an overflow off the chrome**

```rust
# #[cfg(feature = "engine")] {
use xpui::{Rect, Renderer, Theme, testing};

testing::install();
testing::reset();

let viewport = Theme::content_area();
Renderer::clip(viewport);
// Taller than the viewport: only the part inside it reaches the panel.
Renderer::fill_rect(Rect::new(viewport.x(), 0, viewport.width(), 2000), true);
Renderer::clear_clip();

assert_eq!(testing::clips(), vec![Some(viewport), None]);
# }
```

### Reading the panel

#### `Renderer::refresh`

Hands what has been drawn to the panel now, in the middle of a frame.

See [`Surface::refresh`](canvas-and-chrome.md#hostsurfacerefresh) for the host contract. Most screens never call
it: the host refreshes after the screen settles. A screen that paints a
frame before blocking work calls it after that frame is painted, before
the next step runs.

```text
pub fn refresh()
```

**Example — handing a painted frame to the panel**

```rust
use xpui::{Renderer, testing};

testing::install();
testing::reset();

Renderer::refresh();
assert_eq!(testing::refreshes(), 1);
```

#### `Renderer::screen_size`

See [`Surface::screen_size`](canvas-and-chrome.md#hostsurfacescreen_size).

```text
pub fn screen_size() -> Size
```

In logical pixels, in the current orientation, so it changes when the device is
turned. Never assume it.

#### `Renderer::screen_bounds`

The whole panel, as a rect at the origin.

```text
pub fn screen_bounds() -> Rect
```

**Example — the panel as a rect**

```rust
use xpui::{Point, Renderer, testing};

testing::install();

let panel = Renderer::screen_bounds();
assert_eq!(panel.origin, Point::ORIGIN);
assert_eq!(panel.size, Renderer::screen_size());
assert!(!panel.contains(Point::new(panel.width(), 0)));
```

#### `Renderer::icon_size`

See [`Surface::icon_size`](canvas-and-chrome.md#hostsurfaceicon_size).

```text
pub fn icon_size(icon: IconRef) -> i32
```

The host picks the nearest size it ships to `icon.size`. Reserve what this
answers, not what was asked for, and draw nothing when it is 0.

**Example — reserving an icon's real size**

```rust
use xpui::{IconRef, Renderer, testing};

testing::install();

let icon = IconRef::new(3);
let edge = Renderer::icon_size(icon); // reserve this square, or nothing at 0
assert_eq!(edge, icon.size); // the test host ships every size
```

### Reporting for tests

#### `Renderer::describe`

See [`Surface::describe`](canvas-and-chrome.md#hostsurfacedescribe).

```text
pub fn describe(kind: &str, rect: Rect, label: &str, props: &[(&str, &str)])
```

Components call it through [`describe!`](#describe), which a build without the
`inspect` feature compiles to nothing.

**See also:** [`Theme`](theme.md#theme), [`Surface`](canvas-and-chrome.md#hostsurface), [`View`](views.md#view), [geometry](geometry.md)

## `describe!`

Reports a component for tests: `describe!(kind, rect, label, "key" => value, ...)`.

```text
macro_rules! describe
```

`kind` and every key are short lowercase words (`button`, `state`); `label`
and every value are `&str`. It calls [`Renderer::describe`](#rendererdescribe)
with the `inspect` feature, and without it expands to nothing, its arguments
included, so a shipped build carries none of it. An app that draws a component
itself reports it the same way.

Every visible component reports itself as it renders; layout reports nothing.

| Kind | Reported by | Label | State |
|---|---|---|---|
| `text` | `Text`, `StatusText`, `SegmentDigits` | its words | `font` (`body`, `small`, `title`, `reader`, `other`, `digits`), `bold` |
| `button` | `Button`, `BackButton`, a pushed `NavigationScreen`'s bar (its arrow and title) | its title | `style` (`plain`, `bordered`, `prominent`), `focused`; `role=back` |
| `toggle` | `Toggle`, `IconToggle` | its row's title | `state` (`on`, `off`) |
| `slider`, `stepper` | `Slider`, `Stepper` | its title | `value`, `max`; a slider's `state` (`idle`, `focused`, `editing`) |
| `progress` | `ProgressView` | its label | `value`, `total` |
| `badge` | `Badge` | its text | `state` (`todo`, `done`, `wrong`) |
| `bar` | a `NavigationScreen`'s bar | its title, empty when hidden | `pushed`, `detail`, `title` (`shown`, `hidden`) |
| `tabs` | `TabBar` | | `count`, `selected`, `focused` (`-1` for none) |
| `list` | `List` | | `rows`, `selected` |
| `grid` | `CellGrid` | | `columns`, `rows` |
| `group` | `GroupBox`, `Section`, `StatTile` | its caption | a tile's `value`; `role=section` |
| `rule` | `Divider`, a `NavigationScreen`'s bar with its rule (`vertical=no full=yes`) | | `vertical`, `full` |
| `image` | `Image`, `Icon`, a shape, `Path` | | an icon's `icon`; `of` (`shape`, `path`) |
| `dialog` | `Modal`, `OverlayPanel` | its title | `options`, `selected`; `role=panel` |
| `pages` | `PagedView` | | `first`, `shown`, `items` |
| `empty` | `ContentUnavailable`, `LoadingView` | its title | `loading` |
| `focus` | a focus ring, while focused; a `FocusMark` (`mark=own`) | | `mark` |
| `selection` | a mark drawn in a `SelectionStyle` that was set | | `fill`, `stroke` (inks, `none`), `width`, `offset` (as drawn: one number, or top, right, bottom, left) |
| `selected` | a view `.selected(true)` | | |
| `hint` | a `NavigationScreen` hint waiting for a stray tap | | `mode` (`after-stray-tap`), `shown` |

```rust
# #[cfg(feature = "inspect")] {
use xpui::{Button, testing, Point};
use xpui::testing::Node;

testing::install();
testing::reset();
let mut go = testing::lower(Button::new("Go", ()));
go.measure(testing::screen());
go.render(Point::ORIGIN);
let button = &testing::descriptions()[0];
assert_eq!((button.kind.as_str(), button.label.as_str()), ("button", "Go"));
assert_eq!(button.prop("style"), Some("bordered"));
# }
```

## `Ink`

What a shape is painted with.

```text
pub enum Ink
```

A 1-bit panel has two colours and dithers between them; these are the four. Every shape
and inked text call takes one.

| Variant | Abstract |
|---|---|
| `Ink::Black` | The foreground colour. |
| `Ink::White` | The paper: erases, or draws light on dark. |
| `Ink::Grey` | The backend's grey: a dither that reads as grey on a 1-bit panel, 50% on most backends and lighter on some. Text drawn in it is drawn in ink. |
| `Ink::LightGrey` | The backend's light grey: a sparse dither, a quarter of the pixels in ink on dessen and embedded-graphics, that black text stays legible over at every size. What a selection is highlighted with. A backend with no light grey of its own draws its [`Grey`](Ink::Grey). Text drawn in it is drawn in ink. |

## `Shape`

The outline a filled or stroked region follows inside its rect.

```text
pub enum Shape
```

| Variant | Abstract |
|---|---|
| `Shape::Rect` | The rect itself. |
| `Shape::Rounded` | The rect with corners rounded to this radius, capped at half the shorter side. |
| `Shape::Capsule` | The rect with fully round ends: a pill, or a circle when square. |
| `Shape::Circle` | The largest circle centred in the rect. |

A circle in a rect that is not square sits on the centred square, so a shape
never draws outside the rect it was given.

```rust
# use xpui::{Canvas, Ink, Pen, Rect, Shape};
# xpui::testing::install();
let _plate = Canvas::new(|pen: &Pen, bounds: Rect| {
    pen.fill(bounds, Shape::Capsule, Ink::Black);
    pen.stroke(bounds, Shape::Rounded(8), 2, Ink::Grey);
});
```

#### `Shape::fit`

The rect this shape occupies within `rect`, and its corner radius.

```text
pub fn fit(self, rect: Rect) -> (Rect, i32)
```

A circle is a capsule on the centred square. A backend with a native rounded
rectangle draws any shape from these two values.

**See also:** [`Ink`](#ink), [`Pen::fill`](shapes.md#penfill)

## `ScreenChrome`

The screen's own furniture: header band and button hints.

```text
pub struct ScreenChrome
```

**The screen roots call it.** [`NavigationScreen`](navigation.md#navigationscreen)
draws the header and the hints around its content, so a screen built on one
never calls `ScreenChrome`. Its drawing is public only with the `engine`
feature, for a root written outside XPUI, which calls it from `render`; this
reference, built without it, lists what it answers.

The hints are given by meaning, never by position: the host puts `back`,
`confirm`, `previous` and `next` under whichever buttons the user has mapped
to them. Each is a [`Hint`](navigation.md#hint).

**Example — a root drawing its own frame**

```rust
# #[cfg(feature = "engine")] {
use xpui::{Hint, Point, Renderer, ScreenChrome, Size, View, testing};
use xpui::testing::Node;

/// A full-screen frame: the header, then the hints, with nothing between.
struct Frame;

impl<M> Node<M> for Frame {
    fn measure(&mut self, _available: Size) {}

    fn size(&self) -> Size {
        Renderer::screen_size()
    }

    fn render(&self, _origin: Point) {
        Renderer::clear();
        ScreenChrome::draw_screen_header();
        ScreenChrome::draw_button_hints(
            &Hint::Standard,
            &Hint::text("Save"),
            &Hint::None,
            &Hint::None,
        );
    }
}

testing::install();
testing::reset();

Node::<()>::render(&Frame, Point::ORIGIN);

// The test host's navigator calls every screen "Test".
assert_eq!(testing::drawn_headers(), vec![Some("Test".to_string())]);
assert_eq!(testing::drawn_hints().len(), 1);
# }
```

### Reading the title

#### `ScreenChrome::screen_title`

The running screen's own title, from the installed [`Navigator`](navigation.md#navigator).

```text
pub fn screen_title() -> &'static str
```

Under [`App`](app.md#app), the title the top screen returns from
`Screen::title`. A C++ host answers from its own activity manager.

**Example — the title the header shows**

```rust
use xpui::{ScreenChrome, testing};

testing::install();

assert_eq!(ScreenChrome::screen_title(), "Test"); // the test host's navigator
```

## `millis`

Milliseconds since boot.

```text
pub fn millis() -> u32
```

From the installed `Clock`, which is monotonic. It is a `u32`, so it wraps
after about 49.7 days: compare two readings with `wrapping_sub`, never with
`-`, and a timeout still fires across the wrap. How often it advances is the
host's business.

**Nothing arrives to say time has passed.** A timeout, a countdown or an
auto-refresh reads `millis` in [`Screen::tick`](screens.md#screentick), which
runs once per frame whether or not any input arrived, and returns a message
when the deadline has passed. `update` applies it and the runtime repaints.

**Example — a message that disappears after three seconds**

```rust
use xpui::{Screen, Text, View, millis, testing};

const SHOWN_MS: u32 = 3_000;

struct Saved {
    shown_at: Option<u32>,
}

impl Screen for Saved {
    type Message = ();

    fn tick(&self) -> Option<()> {
        let at = self.shown_at?;
        (millis().wrapping_sub(at) >= SHOWN_MS).then_some(())
    }

    fn body(&self) -> impl View<()> {
        Text::new(if self.shown_at.is_some() { "Saved" } else { "" })
    }

    fn update(&mut self, _message: ()) {
        self.shown_at = None; // and the runtime repaints
    }
}

testing::install();
testing::reset();

// Shown just before the counter wraps.
let screen = Saved { shown_at: Some(u32::MAX - 1_000) };

testing::set_millis(u32::MAX);
assert_eq!(screen.tick(), None, "one second in");

testing::set_millis(2_500); // wrapped: 3.5 seconds in
assert_eq!(screen.tick(), Some(()));
```

**See also:** [`request_update`](#request_update), [`Screen::tick`](screens.md#screentick), [`Clock`](backend-contract.md#hostclock)

## `request_update`

Asks for a repaint, which e-ink never does on its own.

```text
pub fn request_update()
```

It marks the frame dirty for [`App`](app.md#app) and passes the request on
to the host's `Chrome`. Several requests before the next paint are one paint.
A request made during a paint is for the frame after it.

| From | Call it? |
|---|---|
| a screen's `update` | No: the runtime repaints after every message it dispatches. |
| `Screen::tick`, or anything that changes what shows without a message | Yes. |
| pushing or finishing a screen | No: navigation is a repaint by definition. |

> [!WARNING]
> An e-ink refresh can take a second or more. Call this when
> what the screen shows has changed, not on every tick.

**Example — one request, one paint**

```rust
use xpui::{App, Screen, Text, View, request_update, testing};
use xpui::testing::Node;

struct Clock;

impl Screen for Clock {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Text::new("12:00")
    }

    fn update(&mut self, _message: ()) {}
}

testing::install();
let mut app = App::new(Clock);
app.render();
assert!(!app.is_dirty());

request_update();
request_update();
assert!(app.is_dirty());
assert!(app.render_if_dirty());
assert!(!app.render_if_dirty(), "two requests, one paint");
```

**See also:** [`millis`](#millis), [`App::render_if_dirty`](app.md#apprender_if_dirty), [`Chrome::request_update`](canvas-and-chrome.md#hostchromerequest_update)

## `host::set_network_activity`

Says whether the network is in use, so XPUI shows a small sign in the bar while it is, as UIKit's network activity indicator.

```text
pub fn set_network_activity(active: bool)
```

The sign is the ring of a [`ProgressView::new`](values.md#progressviewnew), a
toolbar glyph's size, at the end of a
[`NavigationScreen`](navigation.md#navigationscreen)'s title room, just before
its toolbar: the title is cut short of it, and nothing in the toolbar moves.
It takes no input. A screen without a bar shows none.

| Call | Does |
|---|---|
| `true`, from idle | Draws the sign at once, on paper where the bar on the panel keeps room for it, and refreshes the panel: a call that blocks follows, and no frame runs until it returns. Drawn and refreshed once, however many calls follow before the next paint. |
| `true`, while in use | A report of progress: the sign moves a step on at the next paint. |
| `false` | Asks for a paint without it. |

A backend calls it round each request it makes: xpui-dessen does round
`dsn_wifi_connect`, `dsn_fetch_to_sd` and `dsn_net_request`, and from
`dsn_fetch_start` to the end `fetch_wait` reports. An app whose requests do
not go through a backend calls it itself. An app that never calls it links
none of the sign's drawing.

```rust
# xpui::testing::install();
xpui::host::set_network_activity(true);
// the request, which blocks
xpui::host::set_network_activity(false);
```

**See also:** [`request_update`](#request_update), [`Popup::show`](indicators.md#popupshow)
