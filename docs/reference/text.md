# Text and fonts

A line of text, and the fonts it is drawn in. A font is named by the role the
text plays, never by typeface, and the host answers with a face it registered,
so every width and line height here comes from the font engine that paints the
text and nothing is estimated.

![A book row: a book icon in outline beside Middlemarch in bold over George Eliot in the small interface face, and a bookmark ribbon at the far edge](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/text_overview.png)

[Images](images.md) is the other half of what puts something on the panel: a
bitmap you ship and an icon the host draws. [Surface and chrome](canvas-and-chrome.md)
is how a host measures and draws the text these name. This page is what each
piece does.

## Topics

| | |
|---|---|
| [`Text`](#text) | Draws text: one line by default, cut with "…" to the width it is offered. |
| [`TextAlignment`](#textalignment) | Where the lines of a wrapped text sit across its width. |
| [`join!`](#join) · [`Piece`](#piece) · [`Padded`](#padded) | Building a label from words and numbers without `core::fmt`. |
| [`host::text_layout`](#fitting-text-to-a-width) | Fitting text to a width, for a widget that draws its own. |
| [`Font`](#font) | A font plus the style it is drawn in, as widgets reach for it. |
| [`FontId`](#fontid-1) | A font the host has registered, as a number only the host can interpret. |
| [`FontRole`](#fontrole-1) | What a piece of text is *for*, rather than which typeface it uses. |
| [`FontStyle`](#fontstyle) | Weight and slant, as a host-independent value. |

## `Text`

Draws text: one line by default, cut with "…" to the width it is offered.

```text
pub struct Text<S = String>
```

![Four lines in the interface face: Regular, Bold, Italic drawn upright, and Bold italic drawn bold, because this host has no italic cut](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/text_styles.png)

| Builder | Sets | When not called |
|---|---|---|
| [`Text::new`](#textnew) | the string | — |
| [`Text::shared`](#textshared) | the app's string, shared, not copied | — |
| [`font`](#textfont) | the font | `Font::ui()`, the interface face |
| [`bold`](#textbold) · [`italic`](#textitalic) | the style, replacing any set before | regular |
| [`foreground`](#textforeground) | the ink | `Ink::Black` |
| [`line_limit`](#textline_limit) · [`wrap`](#textwrap) | how many lines | 1 |
| [`multiline_alignment`](#textmultiline_alignment) | where wrapped lines sit | leading |

The italic lines in the picture are upright. The family its host draws was
never cut in italic, so the host draws the nearest style it has, which is
[`FontStyle`](#fontstyle)'s rule.

**It is measured by the host.** While the tree is laid out, a `Text` asks its
font for the width of its string and the height of a line. A line that fits is
its natural width.

**One line is cut, never overflowed.** A string wider than the space it is
offered measures that width and is drawn cut at a whole character, ending in
"…". A newline also ends a one-line text, with "…" to say more follows.

**Several lines wrap on words.** With [`line_limit`](#textline_limit) or
[`wrap`](#textwrap) it breaks at the last space that fits, at a newline, or
inside a word too long for a line, and measures as wide as it was offered and
as tall as its lines. The breaks are found while it is measured and again while
it is drawn, by walking the string: no line is stored, so wrapping allocates
nothing.

**It draws nothing in a missing face.** In
[`Font::UNAVAILABLE`](#fontunavailable) it measures zero and never hands its
string to the host, so no backend paints it in another face over space nothing
reserved.

**It holds the string it was built with.** Build the string in `update` and
keep it. A `format!` inside `body` runs on every paint and every frame carrying
input, and brings `core::fmt` with it. Words the app keeps anyway, a book's
title say, need no copy at all: [`Text::shared`](#textshared) draws an
`Rc<str>` the app holds, a `Text<Rc<str>>` with every other method of `Text`.

> [!NOTE]
> `bold` and `italic` each replace the style, so `.bold().italic()` is italic.
> For both, pass `Font::ui().with_style(FontStyle::BoldItalic)` to
> [`font`](#textfont).

**Example — styles**

```rust
use xpui::{Font, FontStyle, Text, VStack, vstack};

# xpui::testing::install();
let styles: VStack<()> = vstack![8;
    Text::new("Regular"),
    Text::new("Bold").bold(),
    Text::new("Italic").italic(),
    Text::new("Bold italic").font(Font::ui().with_style(FontStyle::BoldItalic)),
];
```

**Example — a figure formatted once**

```rust
use xpui::{NavigationScreen, Screen, Text, Element, vstack};

struct Battery {
    label: String, // "72%", rebuilt only when the level changes
}

impl Screen for Battery {
    type Message = u8;

    fn body(&self) -> impl Element<u8> {
        NavigationScreen::new(vstack![8;
            Text::new("Battery"),
            Text::new(self.label.as_str()).bold(),
        ])
    }

    fn update(&mut self, percent: u8) {
        self.label = format!("{percent}%");
    }

    fn title(&self) -> Option<&'static str> {
        Some("Power")
    }
}

let mut screen = Battery { label: String::new() };
screen.update(72);
assert_eq!(screen.label, "72%");
```

### Creating text

#### `Text::new`

Text in the default interface font.

```text
pub fn new(content: impl Into<String>) -> Self
```

It asks the installed host for the interface font, so a host must be installed
first; the examples on this page install the test host for that reason. A
string containing an interior NUL may render as empty: a host with a C boundary
cannot pass it.

#### `Text::shared`

Text in the default interface font that shares `content` with the app: words it keeps, a book's title say, drawn every frame with no copy made. Every other method is [`Text`]'s.

```text
pub fn shared(content: Rc<str>) -> Self
```

```rust
use std::rc::Rc;
use xpui::{Font, Text, VStack, vstack};

# xpui::testing::install();
let title: Rc<str> = Rc::from("Dune");
// Built every frame; the words stay the app's.
let _row: VStack<()> = vstack![6;
    Text::shared(title.clone()).bold(),
    Text::new("Frank Herbert").font(Font::ui_small()),
];
```

### Lines

#### `Text::line_limit`

Wraps on words over at most `lines` lines, the last cut with "…".

```text
pub fn line_limit(self, lines: u8) -> Self
```

1 is the default: one line, cut. 0 means no limit, as
[`wrap`](#textwrap).

```rust
use xpui::{Text, TextAlignment};
# xpui::testing::install();
let rules = Text::new("Plant one tree in every row and column.")
    .line_limit(3)
    .multiline_alignment(TextAlignment::Center);
```

#### `Text::wrap`

Wraps on words over as many lines as the text needs.

```text
pub fn wrap(self) -> Self
```

#### `Text::multiline_alignment`

Places each line of a wrapped text across its width.

```text
pub fn multiline_alignment(self, alignment: TextAlignment) -> Self
```

A one-line text is as wide as its line, so this moves nothing there: place it
with its stack's alignment or a frame.

### Font and style

#### `Text::foreground`

Draws in `ink`: `Ink::White` for text on a dark fill. No backend has a legible grey for glyphs, so `Ink::Grey` text is drawn in ink.

```text
pub fn foreground(self, ink: Ink) -> Self
```

`Ink::Grey` is drawn as ink by a host that has no grey text.

#### `Text::font`

Draws in `font` instead of the default.

```text
pub fn font(self, font: Font) -> Self
```

```rust
use xpui::{Font, Text};

# xpui::testing::install();
let caption = Text::new("Last synced an hour ago").font(Font::ui_small());
let page = Text::new("It is a truth universally acknowledged").font(Font::reader());
```

#### `Text::bold`

Draws bold.

```text
pub fn bold(self) -> Self
```

#### `Text::italic`

Draws italic.

```text
pub fn italic(self) -> Self
```

**See also:** [`Font`](#font), [`FontRole`](#fontrole-1), [`ListRow`](lists.md#listrow)

## `TextAlignment`

Where the lines of a wrapped text sit across its width.

```text
pub enum TextAlignment
```

| Variant | |
|---|---|
| `TextAlignment::Leading` | Against the leading edge. |
| `TextAlignment::Center` | Centred. |
| `TextAlignment::Trailing` | Against the trailing edge. |

## `join!`

The given parts, one after another, as a `String`: words (`&str`,
`String`, `char`) and numbers (`u8`, `u32`, `usize`, `i32`, [`Padded`]).

```text
macro_rules! join
```

`format!` links Rust's whole formatting machinery, several kilobytes of an
image that on a small device is also its RAM. A label only ever sets words and
whole numbers side by side, which is all this does. Build it in `update`, as
any string a `Text` holds.

```rust
use xpui::{Padded, join};
let (level, moves, hour, minute) = (3u32, 12u32, 9u32, 5u32);
assert_eq!(join!("Level ", level, "   Moves ", moves), "Level 3   Moves 12");
assert_eq!(join!(hour, ":", Padded(minute, 2)), "9:05");
```

## `Piece`

One part of a [`join!`](crate::join): words, or a number in decimal.

```text
pub trait Piece
```

Implement it for a type of your own to put it in a `join!`.

#### `Piece::push_to`

Appends this part to `out`.

```text
fn push_to(&self, out: &mut String)
```

## `Padded`

A number with zeros in front to make at least `.1` digits: `Padded(5, 2)`
is "05".

```text
pub struct Padded(pub u32, pub usize)
```

## Fitting text to a width

The pieces `Text` is built from, public so a widget that paints its own text,
or a host's chrome, cuts and wraps lines exactly as `Text` does.

#### `host::text_layout::ELLIPSIS`

What a line cut short ends with.

```text
pub const ELLIPSIS: &str = "…"
```

#### `host::text_layout::fit`

The longest prefix of `text` no wider than `width` in `font`: its length
in bytes, and its width.

```text
pub fn fit(text: &str, font: Font, width: i32) -> (usize, i32)
```

Found by halving, so a long string costs a handful of width probes, and always
on a character boundary.

#### `host::text_layout::draw_truncated`

Draws `text` on `canvas`, on one line within `width`, cutting whole characters
and ending with an ellipsis when it does not fit.

```text
pub fn draw_truncated<C: Surface + ?Sized>(canvas: &C, origin: Point, text: &str, font: Font, width: i32, ink: Ink)
```

When not even the ellipsis fits, it draws nothing.

#### `host::text_layout::next_line`

Where the first line of a word-wrapped `text` ends: the byte length of
the line, and the offset the next line starts at.

```text
pub fn next_line(text: &str, font: Font, width: i32) -> (usize, usize)
```

```rust
use xpui::Font;
use xpui::host::text_layout::next_line;
# xpui::testing::install();
let text = "the quick brown fox";
let (end, next) = next_line(text, Font::ui(), 60);
assert_eq!(&text[..end], "the quick");
assert_eq!(&text[next..], "brown fox");
```

## `Font`

A font plus the style it is drawn in, as widgets reach for it.

```text
pub struct Font
```

Fonts are named by what the text is *for*, never by typeface. Which face a
[`FontRole`](#fontrole-1) resolves to is the host's business, and a role survives
the host's assets being changed. A `Font` is `Copy` and compares by face and
style.

| To | Call |
|---|---|
| choose a face | [`role`](#fontrole) · [`ui`](#fontui) · [`ui_small`](#fontui_small) · [`reader`](#fontreader) · [`title`](#fonttitle) |
| set the style | [`bold`](#fontbold) · [`italic`](#fontitalic) · [`with_style`](#fontwith_style) |
| measure | [`text_width`](#fonttext_width) · [`line_height`](#fontline_height) · [`is_available`](#fontis_available) |

**Never estimate a width.** Measure through the font: an estimate drifts from
what is painted, and content drifts off the panel with it. [`Text`](#text)
measures this way for you.

**Example — naming fonts by role**

```rust
use xpui::{Font, FontRole, FontStyle};

xpui::testing::install();
let ui = Font::ui(); // interface text: the widget default
let small = Font::ui_small(); // captions, secondary labels
let reader = Font::reader(); // the face the user reads in
let bold = Font::ui().bold(); // also .italic()
let both = Font::ui().with_style(FontStyle::BoldItalic);

assert_eq!(Font::role(FontRole::Ui), ui);
assert_eq!(both.id(), ui.id(), "a style is not another face");
assert!(ui.text_width("Battery") > 0);
assert!(ui.line_height() > 0);
```

**Example — choosing the face that fits**

```rust
use xpui::{Font, Text, Theme};

xpui::testing::install();
let title = "The Collected Poems of Wallace Stevens";
let room = Theme::content_area().width();
let font = if Font::ui().text_width(title) <= room { Font::ui() } else { Font::ui_small() };
let label = Text::new(title).font(font);
```

### Choosing a face

#### `Font::role`

The host's font for `role`, in regular style.

```text
pub fn role(role: FontRole) -> Self
```

It asks the installed host when it is called, and keeps the answer.

#### `Font::ui`

Interface text: the default for every widget.

```text
pub fn ui() -> Self
```

#### `Font::ui_small`

Smaller interface text, for captions and secondary labels.

```text
pub fn ui_small() -> Self
```

#### `Font::reader`

The face the user chose for reading.

```text
pub fn reader() -> Self
```

#### `Font::title`

Display text, larger than the interface face.

```text
pub fn title() -> Self
```

For a number a screen is about, or the value on a tile. A host with no larger
face answers its largest.

#### `Font::UNAVAILABLE`

A font this build does not ship, which measures zero.

```text
pub const UNAVAILABLE: Font = Font
```

A build may compile a face out, and the host answers its role with this. A
missing face therefore takes no room in a layout, rather than being given a
size nobody measured, and a [`Text`](#text) in it draws nothing: the string
never reaches the host, which might otherwise paint it in a face it does know.

A widget of your own that calls `Renderer::draw_text` directly makes the same
check with [`is_available`](#fontis_available).

```rust
use xpui::{Font, Point, Text, Element, testing};
use xpui::testing::Node;

testing::install();
testing::reset();

let missing = Font::UNAVAILABLE;
assert!(!missing.is_available());
assert_eq!(missing.text_width("Battery"), 0);
assert_eq!(missing.line_height(), 0);

let mut label = Text::new("Battery").font(missing);
Node::<()>::measure(&mut label, testing::screen());
Node::<()>::render(&label, Point::ORIGIN);
assert!(testing::drawn_text().is_empty());
```

### Style

#### `Font::bold`

The same font in bold, replacing any style set before.

```text
pub fn bold(self) -> Self
```

#### `Font::italic`

The same font in italic, replacing any style set before.

```text
pub fn italic(self) -> Self
```

#### `Font::with_style`

The same font in `style`.

```text
pub fn with_style(self, style: FontStyle) -> Self
```

The only way to ask for [`FontStyle::BoldItalic`](#fontstyle).

### Measuring

#### `Font::text_width`

The width `text` paints at, or 0 for a face this build lacks.

```text
pub fn text_width(self, text: &str) -> i32
```

In pixels, in this font's style: bold text is usually wider.

#### `Font::line_height`

The height one line occupies, or 0 for a face this build lacks.

```text
pub fn line_height(self) -> i32
```

Ascent and descent included, so lines stacked at this pitch do not touch.

#### `Font::is_available`

Whether this build ships the face.

```text
pub fn is_available(self) -> bool
```

### Reading a font

What a host is handed when it draws. A screen has no need of these.

#### `Font::id`

The host's id for the face.

```text
pub fn id(self) -> FontId
```

#### `Font::style`

The weight and slant it is drawn in.

```text
pub fn style(self) -> FontStyle
```

**See also:** [`Text`](#text), [`FontRole`](#fontrole-1), [`FontStyle`](#fontstyle), [`FontId`](#fontid)

## `FontId`

A font the host has registered, as a number only the host can interpret.

```text
pub struct FontId(pub i32)
```

The host's side of a [`Font`](#font). A host's `TextMetrics::font` answers a
role with one, and receives it back with every measurement and every string it
draws; see [writing a backend](../writing-a-backend.md). `0` means "this build
does not ship that font". The number is public, `FontId(7)`, because a host
makes them; a screen only ever receives them.

```rust
use xpui::{Font, FontId};

assert!(FontId(7).is_available());
assert!(!FontId::UNAVAILABLE.is_available());
assert_eq!(Font::UNAVAILABLE.id(), FontId::UNAVAILABLE);
```

### Constants and checks

#### `FontId::UNAVAILABLE`

The font a build compiled out, which measures zero.

```text
pub const UNAVAILABLE: FontId = FontId(0)
```

#### `FontId::is_available`

Whether this build ships the font.

```text
pub fn is_available(self) -> bool
```

**See also:** [`Font`](#font), [`Font::UNAVAILABLE`](#fontunavailable)

## `FontRole`

What a piece of text is *for*, rather than which typeface it uses.

```text
pub enum FontRole
```

![Three lines: Interface text, a smaller caption beneath it, and a line in the face chosen for reading](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/text_roles.png)

The host decides what each role means. Naming families here would tie the
framework to one product's assets, and a role survives those assets being
changed.

| Variant | |
|---|---|
| `FontRole::Ui` | Interface text: labels, list rows, values. |
| `FontRole::UiSmall` | Smaller interface text, for captions and secondary labels. |
| `FontRole::Reader` | The face the user chose for reading, including fonts loaded from storage. |
| `FontRole::Title` | Display text: a screen's headline number, a big value on a tile. |

Each has a shorthand on `Font`: [`ui`](#fontui), [`ui_small`](#fontui_small),
[`reader`](#fontreader) and [`title`](#fonttitle).

```rust
use xpui::{Font, FontRole, Text, VStack, vstack};

# xpui::testing::install();
assert_eq!(Font::role(FontRole::UiSmall), Font::ui_small());

let roles: VStack<()> = vstack![8;
    Text::new("Interface text"),
    Text::new("A caption beneath it").font(Font::role(FontRole::UiSmall)),
    Text::new("The face chosen for reading").font(Font::role(FontRole::Reader)),
];
```

**See also:** [`Font::role`](#fontrole), [`FontStyle`](#fontstyle)

## `FontStyle`

Weight and slant, as a host-independent value.

```text
pub enum FontStyle
```

| Variant | |
|---|---|
| `FontStyle::Regular` | Upright, regular weight. |
| `FontStyle::Bold` | Heavier weight. |
| `FontStyle::Italic` | Slanted. |
| `FontStyle::BoldItalic` | Both. |

`Regular` is the default. The type is `#[repr(u8)]`, and the numbers are what a
host with a C boundary receives: `Regular` is 0, `Bold` 1, `Italic` 2 and
`BoldItalic` 3. A host without a face in that style draws what it has.

```rust
use xpui::{Font, FontStyle};

# xpui::testing::install();
assert_eq!(FontStyle::default(), FontStyle::Regular);
assert_eq!(Font::ui().bold().italic().style(), FontStyle::Italic, "the last one wins");
assert_eq!(Font::ui().with_style(FontStyle::BoldItalic).style() as u8, 3);
```

**See also:** [`Font::with_style`](#fontwith_style), [`FontRole`](#fontrole-1)
