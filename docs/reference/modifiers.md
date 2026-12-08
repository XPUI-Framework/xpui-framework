# Modifiers

Wrappers that change how any view is sized, or what it does when touched,
without the view knowing. Every view has them as methods, so a tree reads as a
chain: `Modifiers::<Msg>::frame(Text::new("-"), 44, 44).on_tap(Msg::Down)` is a
glyph in a square that sends a message.

![A brightness row: a minus glyph in a 44-pixel square, a slider at 30% filling the width between, and a plus glyph in a 44-pixel square](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/modifiers_overview.png)

The containers they sit in are in [Layout](layout.md). Translating a
component's messages into a screen's, `.map`, is
[`ViewExt::map`](views.md#viewextmap).

## Topics

| | |
|---|---|
| [`Modifiers`](#modifiers) | Chainable modifiers, available on every view. |
| [`Frame`](#frame) | Gives a view a fixed size, centring it in the space that makes. |
| [`Flexible`](#flexible) | Makes any view absorb leftover space along its parent's stacking axis. |
| [`Tappable`](#tappable) | Makes any view report a touch as a message. |
| [`BackTap`](#backtap) | A view whose touch acts as the Back key. |
| [`Adjustable`](#adjustable) | A view that is one adjustable focus stop. |

## The modifiers at a glance

| Modifier | Wraps the view in | Effect |
|---|---|---|
| [`.on_tap(message)`](#modifierson_tap) | `Tappable` | A touch, and Confirm while focused, send `message`. |
| [`.on_touch(message)`](#modifierson_touch) | `Tappable` | A touch sends `message`; the view stays out of the focus order. |
| [`.on_touch_back()`](#modifierson_touch_back) | `BackTap` | A touch acts as the Back key; the view stays out of the focus order. |
| [`.adjustable(make, reading)`](#modifiersadjustable) | `Adjustable` | One focus stop over the whole view; Left and Right send `make(value)`. |
| [`.on_long_press(message)`](#modifierson_long_press) | `Tappable` | As `.on_tap`, and a finger held for 500 ms sends `message` too, once. |
| [`.flexible()`](#modifiersflexible) | `Flexible` | Absorbs leftover space in a stack, the way a `Spacer` does. |
| [`.frame(width, height)`](#modifiersframe) | `Frame` | Fixes the size and centres the view in it. |
| [`.map(convert)`](views.md#viewextmap) | `Mapped` | Folds a component's messages into this screen's. |

**Order matters.** Each modifier wraps what is to its left, so the chain reads
inside out:

| Chain | What it does |
|---|---|
| `.frame(44, 44).on_tap(m)` | The whole 44-pixel square is the touch target. What a glyph a few pixels wide wants. |
| `.on_tap(m).frame(44, 44)` | The target grows from the glyph to the theme's minimum touch size, centred on the glyph, and not necessarily to the square. The growth catches only touches that land on no other control: a touch inside what a neighbour drew is the neighbour's. |
| `.on_tap(m).flexible()` · `.flexible().on_tap(m)` | The same: a tappable view that is flexible. `Tappable` passes flexibility through. |
| `.flexible().frame(w, h)` | **Not flexible.** A frame states a size, and hides the flexibility of what it holds. |

## `Modifiers`

Chainable modifiers, available on every view.

```text
pub trait Modifiers<M>: Element<M>
```

Every element implements it, through a blanket implementation for anything
that is an `Element<M>`: every primitive and every `View`. Nothing implements
it by hand.

> [!NOTE]
> **Some views need their message type named.** `Text`, `Icon`, `Image`,
> `Divider` and `Spacer` are views for *every* message type. `.on_tap(message)`
> learns the type from `message`, but `.frame` and `.flexible` have nothing to
> learn it from, even inside a stack, and the compiler asks for type
> annotations. Name it: `Modifiers::<Msg>::frame(Text::new("-"), 44, 44)`. A
> view that carries its own type, such as a `Slider<Msg>` or a `VStack<Msg>`,
> chains directly.

**Example — a brightness row**

```rust
use xpui::{Alignment, HStack, Modifiers, Reading, Slider, Text, hstack};

#[derive(Clone, Copy)]
enum Msg {
    Set(i32),
    Down,
    Up,
}

# xpui::testing::install();
let row: HStack<Msg> = hstack![8;
    Modifiers::<Msg>::frame(Text::new("-"), 44, 44).on_tap(Msg::Down),
    Slider::new(Reading { value: 30, max: 100 }).on_change(Msg::Set).flexible(),
    Modifiers::<Msg>::frame(Text::new("+"), 44, 44).on_tap(Msg::Up),
]
.align(Alignment::Center);
```

**Example — a tap on a bare view**

```rust
use xpui::{Modifiers, Text};

#[derive(Clone, Copy)]
enum Msg {
    Decrement,
}

# xpui::testing::install();
// `message` says which type is meant, so nothing needs naming.
let minus = Text::new("-").on_tap(Msg::Decrement);
```

### Required methods

None: every method has a body.

### Provided methods

#### `Modifiers::on_tap`

Report a touch on this view, or Confirm while it holds focus, as `message`.

```text
fn on_tap(self, message: M) -> Tappable<impl Node<M>, M>
```

The view becomes a focus stop, in the order the tree reads, so Up and Down reach
it and a finger and a button produce the same message. The message is cloned
each time it is sent, so it is a value, never a closure.

#### `Modifiers::on_touch`

Report a touch as `message`, **without** joining the focus order.

```text
fn on_touch(self, message: M) -> Tappable<impl Node<M>, M>
```

For controls that are meant for a finger and would otherwise add a stop that
buttons have no way to activate. On a device with no touch panel the view does
nothing at all.

#### `Modifiers::adjustable`

Make this view one focus stop that Left and Right adjust, sending `make(value)`
for the value the keys move `reading` to.

```text
fn adjustable(self, make: fn(i32) -> M, reading: crate::view::Reading) -> Adjustable<impl Node<M>, M>
```

Up and Down stop on the view once, and Left and Right move the value, or open
an edit that Confirm commits, as a `Slider`'s keys do. The stop covers the
whole view, so a name and a number above a track scroll into sight with it;
a touch is left to what is inside. A track inside, built
[`without_focus`](controls.md#sliderwithout_focus), learns from the stop that
the keys are on it, and draws and reports itself as focused or open.

**Example — a control of your own, one stop over its name and its track**

```rust
use xpui::{Modifiers, Reading, Slider, Text, VStack, vstack};

#[derive(Clone)]
enum Msg {
    Volume(i32),
}

# xpui::testing::install();
let volume = Reading { value: 4, max: 10 };
let track = Slider::new(volume).on_change(Msg::Volume).without_focus();
let control = vstack![4; Text::new("Volume"), track].adjustable(Msg::Volume, volume);
# let _: VStack<Msg> = vstack![0; control];
```

#### `Modifiers::on_touch_back`

Act as the Back key when touched, **without** joining the focus order: the
screen is finished, or the dialog that is up is dismissed.

```text
fn on_touch_back(self) -> BackTap<impl Node<M>>
```

A tap acts as the Back key does: the screen is finished, or the dialog that is
up is dismissed, and the screen is sent nothing. For a back control drawn for
a finger, as [`BackButton`](buttons.md#backbutton) is.

#### `Modifiers::on_long_press`

Report a press held past the long-press threshold as `message`, in addition to an ordinary tap.

```text
fn on_long_press(self, message: M) -> Tappable<impl Node<M>, M>
```

It declares a tap, a focus stop and a long press, all sending the same
`message`. A quick tap sends it on release, Confirm sends it while the view
holds focus, and a finger resting on the view sends it once the hold reaches
500 ms, the delay before a held key starts repeating.

**One press sends one message.** A hold fires while the finger is still down,
and the release that ends it sends nothing, so a view never hears a long press
followed by a tap. A finger that slides off the view before the threshold fires
no long press. A hold the loop could not see, because the panel was busy
refreshing, starts timing again from the frame that next sees it.

**A hold that means something else.** Keep the tap on the view and put a
hold-only region around it with [`Tappable::accepting`](#tappableaccepting). A
tap resolves to the innermost region that takes a tap, and a hold to the
innermost region that takes a hold, so each finds its own message.

**Example — open on a tap, a menu on a hold**

```rust
use xpui::{InputMask, Interactions, Modifiers, Point, Text, Element, testing};
use xpui::testing::Node;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Msg {
    Open,
    Menu,
}

testing::install();
let mut book = Text::new("Middlemarch")
    .on_tap(Msg::Open)
    .on_tap(Msg::Menu)
    .accepting(InputMask::LONG_PRESS);
book.measure(testing::screen());
let mut out = Interactions::new(0);
book.interactions(Point::ORIGIN, &mut out);

// Resolved the way the runtime resolves them: the innermost region that takes it.
let innermost = |kind: InputMask| {
    let item = out.items().iter().rev().find(|item| item.mask.contains(kind))?;
    item.trigger.resolve(item.rect, item.rect.x())
};
assert_eq!(innermost(InputMask::TAP), Some(Msg::Open));
assert_eq!(innermost(InputMask::LONG_PRESS), Some(Msg::Menu));
```

#### `Modifiers::flexible`

Absorb the space fixed-size siblings leave along the stacking axis.

```text
fn flexible(self) -> Flexible<impl Node<M>>
```

See [`Flexible`](#flexible) for which views grow into that space and which do
not.

#### `Modifiers::frame`

Fix this view's size, centring it in the frame; an axis of zero or less stays natural.

```text
fn frame(self, width: i32, height: i32) -> Frame<impl Node<M>>
```

| Parameter | Meaning |
|---|---|
| `width` | The frame's width in pixels, or `0` to keep the view's own. |
| `height` | The frame's height in pixels, or `0` to keep the view's own. |

The frame's [`width`](#framewidth) and [`height`](#frameheight) can be changed after.

**See also:** [`Frame`](#frame), [`Flexible`](#flexible), [`Tappable`](#tappable), [`ViewExt::map`](views.md#viewextmap)

## `Frame`

Gives a view a fixed size, centring it in the space that makes.

```text
pub struct Frame<V: ?Sized>
```

![Above a rule, a minus and a plus glyph touching; below it, the same two glyphs each centred in a 44-pixel square, so they sit well apart](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/modifiers_frame.png)

A "-" glyph is a few pixels wide, but the control it stands for is a row-height
square. Framing it keeps the glyph where the eye expects it, and gives
[`Tappable`](#tappable) a sensible rectangle to grow from. A frame draws
nothing of its own.

| Builder | Sets | When not called |
|---|---|---|
| [`width`](#framewidth) | a fixed width | the view's own width |
| [`height`](#frameheight) | a fixed height | the view's own height |

How it measures:

- A fixed axis is what the child is offered, so a flexible child fills the frame
  rather than overflowing it. A natural axis offers the child what the frame was
  offered.
- **A frame is never smaller than its child.** A child larger than the fixed
  size makes the frame grow to fit it; nothing is clipped.
- The child is centred on both axes, and its touch targets move with it.
- A frame always counts towards its stack's extent across, even around a
  `Spacer`, because it states a size on purpose. It is never flexible, whatever
  it holds.

**Example — two glyphs in square tap zones**

```rust
use xpui::{Divider, Modifiers, Text, VStack, hstack, vstack};

# xpui::testing::install();
let comparison: VStack<()> = vstack![8;
    hstack![0; Text::new("-"), Text::new("+")],
    Divider::new(),
    hstack![0;
        Modifiers::<()>::frame(Text::new("-"), 44, 44),
        Modifiers::<()>::frame(Text::new("+"), 44, 44),
    ],
];
```

**Example — one axis fixed, and a child larger than the frame**

```rust
use xpui::{Modifiers, Size, Text, Element};
use xpui::testing::Node;

# xpui::testing::install();
let offered = Size::new(480, 800);
let mut text = Text::new("Battery");
Node::<()>::measure(&mut text, offered);
let natural = Node::<()>::size(&text);

let mut row_height = Modifiers::<()>::frame(Text::new("Battery"), 0, 44);
Node::<()>::measure(&mut row_height, offered);
assert_eq!(Node::<()>::size(&row_height), Size::new(natural.width, 44), "the width stays natural");

let mut too_short = Modifiers::<()>::frame(Text::new("Battery"), 0, 4);
Node::<()>::measure(&mut too_short, offered);
assert_eq!(Node::<()>::size(&too_short), natural, "the frame grows to its child");
```

### Sizing

#### `Frame::width`

Fixes the width, or leaves it natural when `width` is zero or less.

```text
pub fn width(self, width: i32) -> Self
```

#### `Frame::height`

Fixes the height, or leaves it natural when `height` is zero or less.

```text
pub fn height(self, height: i32) -> Self
```

**See also:** [`Modifiers::frame`](#modifiersframe), [`Padding`](layout.md#padding), [`Tappable`](#tappable)

## `Flexible`

Makes any view absorb leftover space along its parent's stacking axis.

```text
pub struct Flexible<V>
```

![Two rows of minus, slider and plus: in the first the slider is not flexible, fills the whole width, and pushes the plus off the panel; in the second it is flexible and the plus sits at the right edge](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/modifiers_flexible.png)

A stack measures its fixed children against the whole space it was offered, and
its flexible children afterwards, against a share of what is left; see
[how a stack measures](stacks.md#how-a-stack-measures). A slider fills whatever
width it is offered, so between fixed `-` and `+` glyphs it takes the whole row
unless it is flexible, and the `+` lands past the edge.

> [!NOTE]
> **Flexible changes what a view is offered, not what it takes.** A slider, a
> spacer or a stack holding a spacer grows into its share. A `Text` reports its
> natural width whatever it is offered, so a flexible text is no wider, and
> pushes nothing along.

Outside a stack a flexible view is measured as it would be without the wrapper.
It draws, declares and measures exactly as its child does.

**Example — a slider between two glyphs**

```rust
use xpui::{HStack, Modifiers, Reading, Slider, Text, hstack};

# xpui::testing::install();
let row: HStack<()> = hstack![8; Text::new("-"), Slider::new(Reading { value: 40, max: 100 }).flexible(), Text::new("+")];
```

**Example — a flexible text grows no wider**

```rust
use xpui::{HStack, Modifiers, Size, Text, Element, hstack};
use xpui::testing::Node;

# xpui::testing::install();
let mut text = Text::new("Battery");
Node::<()>::measure(&mut text, Size::new(480, 800));

let mut row: HStack<()> = hstack![0; Modifiers::<()>::flexible(Text::new("Battery"))];
row.measure(Size::new(480, 800));
assert_eq!(row.size().width, Node::<()>::size(&text).width);
```

## `Tappable`

Makes any view report a touch as a message.

```text
pub struct Tappable<V, M>
```

The visible size is unchanged; only the *hit* area grows, to at least the
theme's minimum touch target on each axis, centred on what was drawn. A 6-pixel
"-" glyph is a legitimate control, and an impossible thing to hit with a
finger, so the target is widened around it. Nothing is drawn to show the
target, or to show focus: a view that should look focused draws that itself.

| Builder | Sets | When not called |
|---|---|---|
| [`accepting`](#tappableaccepting) | which kinds of input it answers | a tap, and focus with Confirm |

The view's own touch targets are declared before the tappable's, so wrapping a
container still resolves a touch to the innermost control when both cover the
point. A tappable is as flexible as its child. It is a view only when `M` is
`Clone`, because the message is cloned each time it is sent.

**Example — the three ways to respond**

```rust
use xpui::{Icon, IconRef, Modifiers, Text};
# #[derive(Copy, Clone)]
# enum Glyph { Sun }
# impl From<Glyph> for IconRef {
#     fn from(glyph: Glyph) -> IconRef { IconRef::new(glyph as u16) }
# }

#[derive(Clone, Copy)]
enum Msg {
    Decrement,
    ShowContextMenu,
    Toggle,
}

# xpui::testing::install();
Text::new("-").on_tap(Msg::Decrement);
Text::new("Wi-Fi").on_long_press(Msg::ShowContextMenu);
Icon::new(Glyph::Sun).on_touch(Msg::Toggle); // touch only, out of the focus order
```

**Example — the accepted input replaced**

```rust
use xpui::{InputMask, Modifiers, Text};

# xpui::testing::install();
// The same as `Text::new("Close").on_touch(())`.
let close = Text::new("Close").on_tap(()).accepting(InputMask::TAP);
```

### Choosing the input

#### `Tappable::accepting`

Replaces the accepted input kinds, which are [`InputMask::DEFAULT`](interactions.md#inputmask) (a tap plus button focus) until this is called.

```text
pub fn accepting(self, mask: InputMask) -> Self
```

| Parameter | Meaning |
|---|---|
| `mask` | The kinds of input, combined with `union` or `\|`. `TAP` is a touch released inside the target. `FOCUS` makes it a stop Up and Down reach and Confirm fires. `LONG_PRESS` sends the message once, when a finger has rested on the target for 500 ms; see [`on_long_press`](#modifierson_long_press). |

`InputMask::DRAG` offers every frame the finger is down to its target, so a
tappable accepting it sends its message on each of those frames. It is for a
control that reads the position, which a `Tappable` does not.

**See also:** [`Modifiers::on_tap`](#modifierson_tap), [`Frame`](#frame)

## `BackTap`

A view whose touch acts as the Back key: built by `on_touch_back`.

```text
pub struct BackTap<V>
```

Built by [`on_touch_back`](#modifierson_touch_back). Its target grows to the
theme's minimum touch size as a tappable's does, and it is as flexible as its
child.

## `Adjustable`

A view that is one adjustable focus stop: built by `adjustable`.

```text
pub struct Adjustable<V, M>
```

Built by [`adjustable`](#modifiersadjustable). `Slider` and `Stepper` are each
one, over their header line and their track or glyph row.

## Composing views

The modifiers below wrap a view in one of the types after them. Each is
reached as a method on any view, so a tree reads as a chain.

#### `Modifiers::frame_aligned`

Fix this view's size, placing it in the frame by `alignment`; an axis of zero or less stays natural.

```text
fn frame_aligned(self, width: i32, height: i32, alignment: Alignment2D) -> Frame<impl Node<M>>
```

#### `Modifiers::max_width`

Offer this view at most `width` pixels across.

```text
fn max_width(self, width: i32) -> MaxWidth<impl Node<M>>
```

#### `Modifiers::max_width_share`

Offer this view at most `numerator / denominator` of the width it is offered,
rounded down: a value beside its label, at most half the row.

```text
fn max_width_share(self, numerator: i32, denominator: i32) -> MaxWidth<impl Node<M>>
```

#### `Modifiers::padding`

Inset this view by `inset` pixels on every side.

```text
fn padding<'a>(self, inset: i32) -> Padding<'a, M> where Self: 'a, M: 'static,
```

#### `Modifiers::padding_edges`

Inset this view by `insets`, one per side.

```text
fn padding_edges<'a>(self, insets: Insets) -> Padding<'a, M> where Self: 'a, M: 'static,
```

#### `Modifiers::padding_centred`

Inset this view by at least `insets`, centred left to right in what it is offered as far as they allow: labels hanging off one side keep their room without pushing the view off the middle.

```text
fn padding_centred(self, insets: Insets) -> PaddingCentred<impl Node<M>>
```

#### `Modifiers::padding_fraction`

Inset this view on every side by `part` / `whole` of the space it is offered: a dot over the middle quarter of a cell is the cell inset by 3 / 8, at every size.

```text
fn padding_fraction(self, part: i32, whole: i32) -> PaddingFraction<impl Node<M>>
```

#### `Modifiers::background`

Paint `shape` behind this view, at its bounds: filled in an ink (`Ink::Black`),
outlined (`Paint::Stroke(2, Ink::Black)`), or not at all (`Paint::None`), so a style chosen
at run time is one modifier.

```text
fn background(self, shape: Shape, paint: impl Into<Paint>) -> Decorated<impl Node<M>>
```

#### `Modifiers::border`

Outline this view's bounds in `shape`, `width` pixels wide, in ink: the shape first, as in `background`.

```text
fn border(self, shape: Shape, width: i32) -> Decorated<impl Node<M>>
```

#### `Modifiers::overlay`

Lay `view` over this one, centred and offered this one's size: a badge on an icon, a figure on a ring. This view decides the size. To put a dialog over a whole screen, use `NavigationScreen::cover`.

```text
fn overlay<O: Element<M>>(self, view: O) -> Overlay<impl Node<M>, impl Node<M>>
```

The overlay never grows the view under it, and is placed centred unless its
[`Overlay::align`](#overlayalign) says otherwise. It belongs to that view: it
moves and scrolls with it. For a dialog over the whole screen, which stays put
and leaves the rest of the screen dead, see
[`NavigationScreen::cover`](navigation.md#navigationscreencover), which
compares the two.

#### `Modifiers::focus_ring`

Ring this view while something inside it holds the key focus.

```text
fn focus_ring(self) -> FocusRing<impl Node<M>>
```

#### `Modifiers::selection_style`

Mark every selection in this view, focus rings, buttons and tabs alike, in `style` rather than the app's.

```text
fn selection_style(self, style: SelectionStyle) -> SelectionStyled<impl Node<M>>
```

#### `Modifiers::selected`

Mark this view in the selection style in force while `selected`: the app's selection, shown on every board, not the key focus.

```text
fn selected(self, selected: bool) -> Selected<impl Node<M>>
```

#### `Modifiers::selected_in`

Mark this view in `style` while `selected`, on every board, leaving the style in force round it as it is.

```text
fn selected_in(self, selected: bool, style: SelectionStyle) -> SelectedIn<impl Node<M>>
```

#### `Modifiers::focus_mark`

Call `draw(bounds, focused)` over this view as it paints, `focused` while something inside it holds the key focus: a mark of its own.

```text
fn focus_mark<F: Fn(&Pen, Rect, bool)>(self, draw: F) -> FocusMark<impl Node<M>, F>
```

#### `Modifiers::hidden_if`

Keep this view's space but draw and declare nothing while `hidden`.

```text
fn hidden_if(self, hidden: bool) -> Hidden<impl Node<M>>
```

#### `Modifiers::confirmation_dialog`

Lay a confirmation dialog over this view while `presented` holds: a choice sends `on_select(index)`, and Back or a tap outside it sends `on_dismiss`.

```text
fn confirmation_dialog<S: Into<String>>(self, presented: bool, title: impl Into<String>, choices: impl IntoIterator<Item = S>, on_select: fn(usize) -> M, on_dismiss: M) -> ConfirmationDialog<Self, M> where M: Clone,
```

### Placing the child

#### `Frame::align`

Places the child in the frame by `alignment`, centred unless this is called.

```text
pub fn align(mut self, alignment: Alignment2D) -> Self
```

#### `Modifiers::report`

Report this view for tests (the `inspect` feature) as `report` says; without
the feature the view is left as it was.

```text
fn report(self, report: Report) -> impl Element<M>
```

#### `Modifiers::frame_min`

Make this view at least `width` by `height`, centred in the room it gains; it
is offered what it was.

```text
fn frame_min(self, width: i32, height: i32) -> FrameMin<impl Node<M>>
```

#### `Modifiers::frame_fill`

Give this view all the room it is offered on every bounded axis, centred in it.

```text
fn frame_fill(self) -> FrameFill<impl Node<M>>
```

#### `Modifiers::fill_width`

Take all the width offered, at this view's own height, placed at `alignment`
across it. Flexible, so in a stack it takes the room its neighbours leave: a
title before a trailing badge, a label before its value.

```text
fn fill_width(self, alignment: Alignment) -> FrameFill<impl Node<M>>
```

#### `Modifiers::compressible`

Report no wider than offered, even when the content is wider, placed at
`alignment` across that width: a row that gives up its gap before it pushes
past its parent.

```text
fn compressible(self, alignment: Alignment) -> Compressible<impl Node<M>>
```

#### `Modifiers::background_view`

Lay `view` behind this one, offered this one's size: a background drawn of its
own, a plaque.

```text
fn background_view<B: Element<M>>(self, view: B) -> Overlay<impl Node<M>, impl Node<M>>
```

#### `Modifiers::when_focused`

Paint `look` in this view's place while something inside it holds the key
focus: a card inverted when it is the one Confirm would open.

```text
fn when_focused<L: Element<M>>(self, look: L) -> Focused<impl Node<M>, impl Node<M>>
```

## `Decorated`

A view with a shape filled behind it, or outlined over its edge.

```text
pub struct Decorated<V>
```

### Members

#### `Decorated::background`

`child` with `shape` filled in `ink` behind it.

```text
pub fn background(child: V, shape: Shape, ink: Ink) -> Self
```

#### `Decorated::border`

`child` with `shape` outlined `width` pixels wide over its edge: nothing at all
for a width of 0 or less.

```text
pub fn border(child: V, shape: Shape, width: i32) -> Self
```

#### `Decorated::ink`

The ink the shape is painted in.

```text
pub fn ink(mut self, ink: Ink) -> Self
```

#### `Decorated::painted`

`child` with `shape` painted behind it as `paint` says.

```text
pub fn painted(child: V, shape: Shape, paint: Paint) -> Self
```

#### `Decorated::behind`

The outline drawn before the view rather than after it.

```text
pub fn behind(self) -> Self
```

## `Overlay`

A view with another laid over it, offered the first one's size and placed by an [`Alignment2D`], centred unless told otherwise.

```text
pub struct Overlay<V, O>
```

### Members

#### `Overlay::align`

Places the overlay by `alignment`.

```text
pub fn align(mut self, alignment: Alignment2D) -> Self
```

#### `Overlay::behind`

Drawn behind the view rather than over it.

```text
pub fn behind(self) -> Self
```

## `FocusRing`

A view outlined while something inside it holds the key focus: 3 pixels wide, 4 outside its bounds.

```text
pub struct FocusRing<V>
```

### Members

#### `FocusRing::shape`

The ring's shape, a rounded rectangle unless this is called.

```text
pub fn shape(mut self, shape: Shape) -> Self
```

It is drawn in the [`SelectionStyle`](#selectionstyle) in force, the ring
unless one is set: a fill goes behind the view, an outline over it.

#### `FocusRing::reported`

Whether the ring reports itself (`focus`) to tests: a component that reports
its own focus says no.

```text
pub fn reported(self, reported: bool) -> Self
```

## Marking a selection

Everything that shows a selection draws it in one
[`SelectionStyle`](#selectionstyle): a [`FocusRing`](#focusring), a focused
[`PushButton`](buttons.md#pushbutton) or [`TabBar`](pages.md#tabbar) cell,
a view the app marks with [`.selected(is)`](#modifiersselected), and a
[`Grid`](grids.md#grid)'s cursor once
[`mark_selection`](grids.md#gridmark_selection) is called. The ring by
default, so an app that sets none looks as it always did and links none of
this. Set one for the whole app with
[`set_selection_style`](#set_selection_style), or round part of a screen
with [`.selection_style(style)`](#modifiersselection_style); the nearest one
round a view wins. A theme-drawn [`List`](lists.md#list) marks its row the
host's way and takes no style.

The key focus and the app's selection are two things. The focus is where
Confirm goes; on a board without keys a screen has none, and no ring. The
app's selection, the current row of a launcher, say, is the app's state:
`.selected(is)` shows it on every board, and
[`.selected_in(is, style)`](#modifiersselected_in) in a style it carries,
leaving the app's, and so the focus of the controls round it, as it is.
Art no style describes draws its
own mark from the raw focus with [`.focus_mark(draw)`](#modifiersfocus_mark),
over a style of [`none`](#selectionstylenone) so a component's own ring
stays away; a grid cell reads [`GridCell::selected`](grids.md#gridcell).

A styled mark reports itself as `selection`, with its `fill` and `stroke`
inks (`none` for none), its `width` and its `offset` as drawn, one number
or four (top, right, bottom, left); a focus ring with no style set reports
as it always did, as `focus` and a button's `focused=yes`, and a selected
view as `selected`.

```rust
use xpui::{Ink, Modifiers, SelectionStyle, Shape, Text, set_selection_style};

# xpui::testing::install();
# let current = true;
// The app's style: a grey band behind what is selected.
set_selection_style(SelectionStyle::filled(Ink::Grey));
// The current row, marked on every board.
let _row = Modifiers::<u8>::padding(Text::new("Recents"), 8).selected(current);

// One cell: a frame 5 px wide inside its bounds, its focus alone.
let frame = SelectionStyle::none().stroke(5, Ink::Black).shape(Shape::Rect);
let _cell = Modifiers::<u8>::frame(Text::new("7"), 48, 48)
    .on_tap(7)
    .focus_ring()
    .selection_style(frame);
```

## `SelectionStyle`

How a selected or focused view is marked: a fill behind it, an outline over it, both, or nothing.

```text
pub struct SelectionStyle
```

Start from [`ring`](#selectionstylering), [`filled`](#selectionstylefilled)
or [`none`](#selectionstylenone) and change what differs. A fill is drawn
before the view, so the view's text stands on it; an outline after it. The
mark never reaches more than 7 px outside the view, the room a layout keeps
round a control, so it stays 2 px clear of any rule; inside a
[`Grid`](grids.md#grid) it stays clear of the grid's rules too, and in a
[`TabBar`](pages.md#tabbar) 2 px below the bar's line.

### Presets

#### `SelectionStyle::none`

No mark at all: for a view that draws its own with [`focus_mark`](crate::Modifiers::focus_mark), or a start to add a fill or a stroke to.

```text
pub const fn none() -> Self
```

#### `SelectionStyle::ring`

The focus ring: 3 pixels of ink, 4 pixels outside the view, following its shape. The default.

```text
pub const fn ring() -> Self
```

#### `SelectionStyle::filled`

`ink` filled behind the view, over its bounds, with no outline.

```text
pub const fn filled(ink: Ink) -> Self
```

### Changing a style

#### `SelectionStyle::fill`

`ink` filled behind the view.

```text
pub const fn fill(mut self, ink: Ink) -> Self
```

#### `SelectionStyle::no_fill`

Nothing filled behind the view.

```text
pub const fn no_fill(mut self) -> Self
```

#### `SelectionStyle::stroke`

An outline `width` pixels wide in `ink`, inside the mark's edge, over the view; 0 wide, none.

```text
pub const fn stroke(mut self, width: i32, ink: Ink) -> Self
```

#### `SelectionStyle::no_stroke`

No outline.

```text
pub const fn no_stroke(mut self) -> Self
```

#### `SelectionStyle::shape`

The mark in `shape`, whatever the view's own.

```text
pub const fn shape(mut self, shape: Shape) -> Self
```

A rounded mark grows its corners with its furthest edge.

#### `SelectionStyle::offset`

The mark's outer edge `offset` pixels outside the view's bounds on every side; negative, inside them. At most 7.

```text
pub const fn offset(self, offset: i32) -> Self
```

The ring's is 7: 4 px of space and its 3 px stroke.

#### `SelectionStyle::offset_edges`

The mark's outer edge `edges` outside the view's bounds, side by side; negative, inside them. At most 7 on any side.

```text
pub const fn offset_edges(mut self, edges: Insets) -> Self
```

As [`padding_edges`](#modifierspadding_edges) is to `padding`.

## `set_selection_style`

Makes `style` the mark of every selection in the app, from the next frame.

```text
pub fn set_selection_style(style: SelectionStyle)
```

The focus of every control, ring, tab and button that shows one, and every
[`selected`](#modifiersselected) view and grid cursor.

## `SelectionStyled`

A view whose selections, and those of everything inside it, are marked in a style of its own.

```text
pub struct SelectionStyled<V>
```

## `Selected`

A view marked while the app says it is selected: a fill behind it, an outline over it, in the [`SelectionStyle`](crate::SelectionStyle) in force.

```text
pub struct Selected<V>
```

The selection is the app's state, not the key focus, so it shows on every
board, one without keys too: the current row of a launcher, say, that a tap
or a key moves. The mark follows a rect unless the style names a shape, and
reaches no more than 7 px outside the view. With no style set it is the
ring.

```rust
use xpui::{Ink, Modifiers, SelectionStyle, Text};

# xpui::testing::install();
# let current = true;
let _row = Modifiers::<()>::padding(Text::new("Recents"), 8)
    .selected(current)
    .selection_style(SelectionStyle::filled(Ink::Grey));
```

## `SelectedIn`

A view marked in a style of its own while the app says it is selected, whatever style is in force round it.

```text
pub struct SelectedIn<V>
```

As [`Selected`](#selected), on every board, but the style travels with the
view: the app's style, and with it the focus of the buttons and controls
round it, is left as it is, and nothing is set while the child paints.

```rust
use xpui::{Ink, Modifiers, SelectionStyle, Text};

# xpui::testing::install();
# let current = true;
// A grey band behind the current row; a button's focus keeps its ring.
let _row = Modifiers::<()>::padding(Text::new("Recents"), 8)
    .selected_in(current, SelectionStyle::filled(Ink::Grey));
```

## `FocusMark`

A view that hands whether something inside it holds the key focus to a drawing of its own, over the view, every time it paints.

```text
pub struct FocusMark<V, F>
```

For game art whose selection no style describes: a dot in a cell, a thicker
outline on a die. A screen never sees focus, so this is where a mark learns
it. It reports `focus` with `mark=own` while focused.

```rust
use xpui::{Ink, Modifiers, Pen, Rect, Shape, Text};

# xpui::testing::install();
let _cell = Modifiers::<u8>::frame(Text::new("4"), 60, 60)
    .on_tap(4)
    .focus_mark(|pen: &Pen, bounds: Rect, focused: bool| {
        if focused {
            let (x, y) = (bounds.x() + bounds.width() / 2, bounds.y() + bounds.height() / 2);
            pen.fill(Rect::new(x - 4, y - 4, 8, 8), Shape::Rect, Ink::Black);
        }
    });
```

## `Hidden`

A view that, while hidden, keeps its place in the layout but draws and declares nothing.

```text
pub struct Hidden<V>
```

## `MaxWidth`

A view offered no more than a given width, however much there is.

```text
pub struct MaxWidth<V>
```

### Members

#### `MaxWidth::share`

`child`, offered at most `numerator / denominator` of the width it is offered,
rounded down: half is `(1, 2)`. A share past the whole is the whole, and a
denominator under 1 offers nothing.

```text
pub fn share(child: V, numerator: i32, denominator: i32) -> Self
```

## `PaddingFraction`

A view inset on every side by a fraction of the space it is offered.

```text
pub struct PaddingFraction<V>
```

For art that keeps its proportions at every size: a dot over the middle
quarter of a cell is the cell inset by three eighths, whatever the cell's
size. Each axis is inset by its own extent's share, never past its middle;
an unbounded axis, as in a scroll view, is not inset.

```rust
use xpui::{Ink, Modifiers, Rectangle};

# xpui::testing::install();
// A square over the middle quarter of the space it is given.
Modifiers::<()>::padding_fraction(Rectangle::new().fill(Ink::White), 3, 8);
```

### Members

#### `PaddingFraction::at_most`

Insets by at most `most` pixels, however large the space.

```text
pub fn at_most(self, most: i32) -> Self
```

For a frame that thickens with its cell up to a weight and no further: the
inside of sudoku's cursor is the cell inset by a twelfth, at most 5 px.

## `PaddingCentred`

A view inset by at least `insets`, centred left to right in the space it is offered as far as the insets allow.

```text
pub struct PaddingCentred<V: ?Sized>
```

Built by [`padding_centred`](#modifierspadding_centred). For a board with
labels hanging off one side: the room the labels need is an inset, yet the
board itself sits in the middle of the screen wherever that leaves the labels
their room, and moves over only as far as they need where it does not. It
takes the whole width it is offered (when that is bounded), so wrap a view
that is as wide as it draws, not one that fills what it is given.

```rust
use xpui::{Insets, Modifiers, Rectangle};

# xpui::testing::install();
// A 100 px board, 60 px kept on its left for labels.
let insets = Insets { top: 0, right: 0, bottom: 0, left: 60 };
let board = Modifiers::<()>::frame(Rectangle::new(), 100, 100);
Modifiers::<()>::padding_centred(board, insets);
```

## `ConfirmationDialog`

A view with a [`Modal::confirm`] over it while the screen presents one.

```text
pub struct ConfirmationDialog<V, M>
```

## `Paint`

How a `background` paints its shape: not at all, filled, or outlined. An `Ink`
is a fill.

```text
pub enum Paint
```

#### `Paint::None`

Nothing: the view as it is.

#### `Paint::Fill`

The shape filled in this ink.

#### `Paint::Stroke`

The shape outlined this many pixels wide, in this ink.

## `Focused`

A view and the look it takes while something inside it holds the key focus:
built by `when_focused`.

```text
pub struct Focused<V, L>
```

## `FrameMin`

A view at least `least` in size, centred in the room it gains: built by
`frame_min`.

```text
pub struct FrameMin<V>
```

## `FrameFill`

A view filling the room it is offered.

```text
pub struct FrameFill<V: ?Sized>
```

## `Compressible`

A view that reports no wider than it is offered, even when its content is
wider: built by `compressible`.

```text
pub struct Compressible<V>
```

## `Report`

What a component reports of itself with the `inspect` feature: its kind, its
label and its state. Without the feature it is empty, and `report` leaves the
view as it was.

```text
pub struct Report
```

#### `Report::new`

A component of `kind` (`button`, `badge`) labelled `label`.

```text
pub fn new(kind: &'static str, label: &str) -> Self
```

#### `Report::state`

With `key` reported as `value`.

```text
pub fn state(self, key: &'static str, value: &str) -> Self
```

#### `Report::value`

With `value` and `max` reported, for a value control: the value is the open
edit's while the keys are on the control, since the screen is not told it until
the edit is confirmed.

```text
pub fn value(self, value: i32, max: i32) -> Self
```

#### `Report::control_state`

With `state` reported after the value, for a value control: `idle`, `focused`
while the keys are on it, or `editing` while an edit is open on it.

```text
pub fn control_state(self) -> Self
```

#### `Report::whole`

Standing for the whole view: what the view's children report is left out, so a
component built of `Text` and shapes reports as one thing.

```text
pub fn whole(self) -> Self
```

A component composed of `Text` and shapes reports each part; with `whole`
it reports once, as what it is, and a test reads it the way the component
was written to be read.

#### `Report::none`

No report, and none from the view's children: a component that reports nothing
of itself, built of parts that would.

```text
pub fn none() -> Self
```

#### `Report::focused_index`

With `focused` reported last, the index of the stop inside that holds the key
focus, counted from 0, or `-1` while none does: which tab of a row of them, when
each is one stop.

```text
pub fn focused_index(self) -> Self
```

#### `Report::focus`

With `focused` reported last, `yes` while something inside holds the key focus.

```text
pub fn focus(self) -> Self
```

## `layout::placement::Placement`

Placing a view at coordinates of the caller's, for what no stack or frame can
say.

```text
pub trait Placement<M>: Element<M>
```

**The escape hatch.** Stacks, frames and padding place everything a screen
needs, and a body built from them reflows when a font, a panel or a string
changes; a coordinate does not. `Placement` is for what they cannot say, such
as a piece on a board or a marker over a picture. It is not in the prelude, so
a file that places by coordinates imports it by name, and a reviewer asks why.

### Provided methods

#### `layout::placement::Placement::position`

Take the room offered, and put this view's top-left corner, not its centre, at
`(x, y)` inside it, at its own size.

```text
fn position(self, x: i32, y: i32) -> Positioned<impl Node<M>>
```

#### `layout::placement::Placement::offset`

Lay this view out where it would be, then draw it and its taps `dx` across and
`dy` down; its neighbours stay where they were.

```text
fn offset(self, dx: i32, dy: i32) -> Offset<impl Node<M>>
```

## `layout::placement::Positioned`

A view with its top-left corner at a point of the room it is offered: built by
`Placement::position`.

```text
pub struct Positioned<V>
```

## `layout::placement::Offset`

A view drawn, and tapped, away from where it was laid out: built by
`Placement::offset`.

```text
pub struct Offset<V>
```
