# Modifiers

Wrappers that change how any view is sized, or what it does when touched,
without the view knowing. Every view has them as methods, so a tree reads as a
chain: `Modifiers::<Msg>::frame(Text::new("-"), NATURAL.width(44).height(44)).on_tap(Msg::Down)` is a
glyph in a square that sends a message.

![A brightness row: a minus glyph in a 44-pixel square, a slider at 30% filling the width between, and a plus glyph in a 44-pixel square](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/modifiers_overview.png)

The containers they sit in are in [Layout](layout.md). Translating a
component's messages into a screen's, `.map`, is
[`Modifiers::map`](modifiers.md#modifiersmap).

## Topics

| | |
|---|---|
| [`Modifiers`](#modifiers) | Chainable modifiers, available on every view. |
| [`Frame`](#frame) | A frame's sizes in pixels, SwiftUI's `frame(...)` arguments as one value. |
| [`modified::Flexible`](#modifiedflexible) | Makes any view absorb leftover space along its parent's stacking axis. |
| [`modified::Tappable`](#modifiedtappable) | Makes any view report a touch as a message. |
| [`modified::BackTap`](#modifiedbacktap) | A view whose touch acts as the Back key. |
| [`modified::Adjustable`](#modifiedadjustable) | A view that is one adjustable focus stop. |
| [`modified::Bordered`](#modifiedbordered) | A view outlined over its bounds, or with its own outline restyled. |
| [`modified::EdgeBordered`](#modifiededgebordered) | A view with lines inside some of its edges. |
| [`modified::Stroked`](#modifiedstroked) | A view whose lines that set no width are drawn at one. |

## The modifiers at a glance

| Modifier | Wraps the view in | Effect |
|---|---|---|
| [`.on_tap(message)`](#modifierson_tap) | `Tappable` | A touch, and Confirm while focused, send `message`. |
| [`.on_touch(message)`](#modifierson_touch) | `Tappable` | Deprecated: `.on_tap`, under its old name. |
| [`.on_touch_back()`](#modifierson_touch_back) | `BackTap` | A touch acts as the Back key; the view stays out of the focus order. |
| [`.default_focus()`](#modifiersdefault_focus) | — | The screen opens on this control, not its first; the first marked wins. |
| [`.adjustable(make, reading)`](#modifiersadjustable) | `Adjustable` | One focus stop over the whole view; Left and Right send `make(value)`. |
| [`.on_long_press(message)`](#modifierson_long_press) | `Tappable` | As `.on_tap`, and a finger held for 500 ms sends `message` too, once. |
| [`.on_double_press(message)`](#modifierson_double_press) | `Tappable` | As `.on_tap`, and Confirm pressed twice while it holds focus sends `message` too, where the firmware tells one press from two. |
| [`.flexible()`](#modifiersflexible) | `Flexible` | Absorbs leftover space in a stack, the way a `Spacer` does. |
| [`.visible(condition)`](#modifiersvisible) | `Option` | While `condition` is false, the view and its space are gone, as an `if` in the body. |
| [`.frame(frame)`](#modifiersframe) | `Framed` | Sizes the view as SwiftUI's `.frame` does: fixed, at least, at most, or all the room offered. |
| [`.map(convert)`](#modifiersmap) | `Mapped` | Folds a component's messages into this screen's. |

**Order matters.** Each modifier wraps what is to its left, so the chain reads
inside out:

| Chain | What it does |
|---|---|
| `.frame(NATURAL.width(44).height(44)).on_tap(m)` | The whole 44-pixel square is the touch target. What a glyph a few pixels wide wants. |
| `.on_tap(m).frame(NATURAL.width(44).height(44))` | The target grows from the glyph to the theme's minimum touch size, centred on the glyph, and not necessarily to the square. The growth catches only touches that land on no other control: a touch inside what a neighbour drew is the neighbour's. |
| `.on_tap(m).flexible()` · `.flexible().on_tap(m)` | The same: a tappable view that is flexible. `Tappable` passes flexibility through. |
| `.flexible().frame(NATURAL.width(w).height(h))` | **Not flexible.** A frame states a size, and hides the flexibility of what it holds; only a most of `INFINITY` makes a frame flexible. |

## `Modifiers`

Chainable modifiers, available on every view.

```text
pub trait Modifiers<M>: View<M>
```

Every view implements it, through a blanket implementation for anything that
is a `View<M>`: every primitive and every component. Nothing implements it by
hand.

> [!NOTE]
> **Some views need their message type named.** `Text`, `Icon`, `Image`,
> `Divider` and `Spacer` are views for *every* message type. `.on_tap(message)`
> learns the type from `message`, but `.frame` and `.flexible` have nothing to
> learn it from, even inside a stack, and the compiler asks for type
> annotations. Name it: `Modifiers::<Msg>::frame(Text::new("-"), NATURAL.width(44).height(44))`. A
> view that carries its own type, such as a `Slider<Msg>` or a `VStack<Msg>`,
> chains directly.

**Example — a brightness row**

```rust
use xpui::prelude::*;
use xpui::{Alignment, Reading, Slider};

#[derive(Clone, Copy)]
enum Msg {
    Set(i32),
    Down,
    Up,
}

# xpui::testing::install();
let row: HStack<Msg> = hstack![8;
    Modifiers::<Msg>::frame(Text::new("-"), NATURAL.width(44).height(44)).on_tap(Msg::Down),
    Slider::new(Reading { value: 30, max: 100 }).on_change(Msg::Set).flexible(),
    Modifiers::<Msg>::frame(Text::new("+"), NATURAL.width(44).height(44)).on_tap(Msg::Up),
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

Report a touch as `message`: [`on_tap`](#modifierson_tap), under its old name.

```text
fn on_touch(self, message: M) -> Tappable<impl Node<M>, M>
```

**Deprecated: use `on_tap`.** A tap selects, then acts, on every
board, and the keys reach every control, so the two are one.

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

#### `Modifiers::default_focus`

Open the screen on this control, rather than its first: the book's Download, not the More Info before it. SwiftUI's `prefersDefaultFocus`.

```text
fn default_focus(self) -> impl View<M>
```

The first focus stop inside is where focus starts when the screen is first
shown; once it moves, the screen keeps it as before. When more than one view
on a screen is marked, the first in the tree wins. It draws, sizes and
declares as this view does.

```rust
# use xpui::prelude::*;
# use xpui::Button;
# #[derive(Clone)] enum Msg { MoreInfo, Download }
# xpui::testing::install();
# let _: HStack<'_, Msg> =
HStack::controls()
    .push(Button::new("More Info", Msg::MoreInfo))
    .push(Button::new("Download", Msg::Download).default_focus())
# ;
```

#### `Modifiers::on_long_press`

Report a press held past the long-press threshold as `message`, in addition to an ordinary tap.

```text
fn on_long_press(self, message: M) -> Tappable<impl Node<M>, M>
```

It declares a tap, a focus stop and a long press, all sending the same
`message`. A quick tap sends it on release, Confirm sends it while the view
holds focus, and a finger resting on the view sends it once the hold reaches
500 ms, the delay before a held key starts repeating. On a device whose
firmware times its keys, a Confirm held past the firmware's long press sends
the long press too: see `InputSource::long_pressed`.

**One press sends one message.** A hold fires while the finger is still down,
and the release that ends it sends nothing, so a view never hears a long press
followed by a tap. A finger that slides off the view before the threshold fires
no long press. A hold the loop could not see, because the panel was busy
refreshing, starts timing again from the frame that next sees it.

**A hold that means something else.** Keep the tap on the view and put a
hold-only region around it with [`modified::Tappable::accepting`](#modifiedtappableaccepting). A
tap resolves to the innermost region that takes a tap, and a hold to the
innermost region that takes a hold, so each finds its own message.

**Example — open on a tap, a menu on a hold**

```rust
use xpui::{InputMask, Modifiers, Point, Text, View, testing};
use xpui::testing::Interactions;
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

#### `Modifiers::on_double_press`

Report Confirm pressed twice in quick succession, while this view holds focus, as `message`, in addition to an ordinary tap.

```text
fn on_double_press(self, message: M) -> Tappable<impl Node<M>, M>
```

It declares a tap, a focus stop and a double press, all sending `message`. The
double press is the device's to tell: a firmware that tells one press of
Confirm from two says so through `InputSource::double_pressed`, and the runtime
sends the message of the innermost `DOUBLE_PRESS` region drawn round the
focused control. Keys only: a finger's double tap is two taps. On a device that
reports no double press, the view is an ordinary `.on_tap`.

For a double press that means something else, keep the tap and put a region
round the view that takes only the double press, as a long press does:

```rust
use xpui::testing::{Interactions, Node};
use xpui::{InputMask, Modifiers, Point, Text, View, testing};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Msg {
    Open,
    Mark,
}

testing::install();
let mut book = Text::new("Persuasion")
    .on_tap(Msg::Open)
    .on_tap(Msg::Mark)
    .accepting(InputMask::DOUBLE_PRESS);
book.measure(testing::screen());
let mut out = Interactions::new(0);
book.interactions(Point::ORIGIN, &mut out);

let innermost = |kind: InputMask| {
    let item = out.items().iter().rev().find(|item| item.mask.contains(kind))?;
    item.trigger.resolve(item.rect, item.rect.x())
};
assert_eq!(innermost(InputMask::TAP), Some(Msg::Open));
assert_eq!(innermost(InputMask::DOUBLE_PRESS), Some(Msg::Mark));
```

#### `Modifiers::on_appear`

Send `message` when this view comes into sight: SwiftUI's `onAppear`.

```text
fn on_appear(self, message: M) -> impl View<M>
```

A list that loads its next page as the reader nears its end puts it on a row a
few from the last. In a [`LazyVStack`](stacks.md#lazyvstack), a row comes into
sight when a frame builds it in sight and the frame before did not: scrolled
to, it sends once, and again only after it has left and come back. Anywhere
else, it sends on the first frame its screen shows it, and again when the
screen shows once more after another covered it.

#### `Modifiers::boxed`

Erase this view's type, for collecting views of different shapes.

```text
fn boxed<'a>(self) -> AnyView<'a, M> where Self: 'a, M: 'a,
```

The result, an [`AnyView`](views.md#anyview), is itself a view, so it goes anywhere
a view goes. Containers take views by value, and a tree whose
shape is fixed never needs this. It is for a `Vec` of mixed views, or for more
than two branches that build different types; two take [`Either`](views.md#either).

**Example — one stack of different views**

```rust
use xpui::{Divider, Modifiers, Text, VStack, View};

# xpui::testing::install();
let rows: Vec<xpui::AnyView<()>> = vec![
    Text::new("Wi-Fi").boxed(),
    Divider::new().boxed(),
    Text::new("Bluetooth").boxed(),
];
let tree: VStack<()> = VStack::new(8).extend(rows);
```

![Wi-Fi and Bluetooth separated by a one-pixel rule, three views of two types in one stack](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/views_boxed.png)

#### `Modifiers::map`

Translate this view's messages into another type.

```text
fn map<P>(self, convert: fn(M) -> P) -> Mapped<impl Node<M>, M, P>
```

| Parameter | Meaning |
|---|---|
| `convert` | A function from the view's message to the parent's, usually the parent's enum variant: `Msg::Units`. A `fn` pointer, not a closure, so it captures nothing. |

A message a control built with the tree is converted as it is declared; a value
resolved from a touch or a key is converted when it resolves. Layout, painting
and focus pass through unchanged.

**Example — a component with its own messages**

```rust
use xpui::{Modifiers, Screen, Text, View, vstack};

#[derive(Clone, Copy)]
enum UnitMsg {
    Cycle,
}

struct Units {
    binary: bool,
}

impl Units {
    /// Tapping the figure cycles the units, a message the screen never sees.
    fn view(&self, bytes: i32) -> impl View<UnitMsg> + use<> {
        let text = if self.binary {
            format!("{} KiB", bytes / 1024)
        } else {
            format!("{} kB", bytes / 1000)
        };
        Text::new(text).on_tap(UnitMsg::Cycle)
    }

    fn update(&mut self, message: UnitMsg) {
        match message {
            UnitMsg::Cycle => self.binary = !self.binary,
        }
    }
}

#[derive(Clone, Copy)]
enum Msg {
    Units(UnitMsg),
}

struct Storage {
    units: Units,
    free: i32,
}

impl Screen for Storage {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        vstack![8;
            Text::new("Free space"),
            self.units.view(self.free).map(Msg::Units),
        ]
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Units(inner) => self.units.update(inner),
        }
    }
}

let mut storage = Storage { units: Units { binary: false }, free: 182_000 };
storage.update(Msg::Units(UnitMsg::Cycle));
assert!(storage.units.binary);
```

![Free space above the figure 182 kB, which cycles its own units when tapped](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/views_units.png)

A component owns its state and declares its own message type, and the parent
folds it in with `.map()`. Its controls keep their place in the parent's focus
order, exactly where they appear in the tree. There is no registration: a
method that returns `impl View<M>`, as `Units::view` does, composes the same
way as a `View`, and is the short form when nothing needs a type of its own.

> [!NOTE]
> A component may borrow. A stack holds its children for one frame, not for
> `'static`, so `fn view(&self) -> impl View<M>` can show
> `Text::new(self.label.as_str())` without copying the string. The `+ use<>`
> above says the returned view borrows nothing, which is true because `Text`
> owns the string it was handed; leaving it out costs nothing in a body.

**See also:** [`modified::Mapped`](views.md#modifiedmapped)

#### `Modifiers::map_with`

Translate this view's messages into another type, handing `context` along.

```text
fn map_with<C, P>(self, context: C, convert: fn(C, M) -> P) -> Mapped<impl Node<M>, M, P, impl Fn(M) -> P + Copy + 'static> where C: Copy + 'static, M: 'static, P: 'static,
```

#### `Modifiers::flexible`

Absorb the space fixed-size siblings leave along the stacking axis.

```text
fn flexible(self) -> Flexible<impl Node<M>>
```

See [`modified::Flexible`](#modifiedflexible) for which views grow into that space and which do
not.

#### `Modifiers::frame`

Size this view as SwiftUI's `.frame` does, by a [`Frame`].

```text
fn frame<F: FrameSpec>(self, frame: F) -> Framed<impl Node<M>, F::Kind>
```

| Parameter | Meaning |
|---|---|
| `frame` | A [`Frame`](#frame), a chain of its methods from [`NATURAL`](#natural), or [`frame!`](#frame-1). Anything else is refused with what to write instead. |

`FrameSpec` is sealed: the three forms are the only frames there are. See
[`Frame`](#frame) for how each measures.

**See also:** [`Frame`](#frame), [`modified::Flexible`](#modifiedflexible), [`modified::Tappable`](#modifiedtappable), [`Modifiers::map`](modifiers.md#modifiersmap)

## `Frame`

A frame's sizes in pixels, SwiftUI's `frame(...)` arguments as one value.

```text
pub struct Frame
```

| Field or constant | Abstract |
|---|---|
| `NATURAL` | Every size unset and the child centred: [`NATURAL`]. |

![Above a rule, a minus and a plus glyph touching; below it, the same two glyphs each centred in a 44-pixel square, so they sit well apart](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/modifiers_frame.png)

A "-" glyph is a few pixels wide, but the control it stands for is a row-height
square. Framing it keeps the glyph where the eye expects it, and gives
[`modified::Tappable`](#modifiedtappable) a sensible rectangle to grow from. A frame draws
nothing of its own.

Its fields are named as the methods that set them, below: `width`,
`height`, `min_width`, `max_width`, `min_height`, `max_height` and
`alignment`, all `i32` pixels but the last. A negative field is unset; zero
is zero. `width` and `height` fix an axis and
beat its least and most. A frame is written three ways, each SwiftUI's
`.frame(...)`:

| What | SwiftUI | Written out | Built | Labelled |
|---|---|---|---|---|
| fixed size | `.frame(width: 44, height: 44)` | `Frame { width: 44, height: 44, ..NATURAL }` | `NATURAL.width(44).height(44)` | `frame!(width: 44, height: 44)` |
| one fixed axis | `.frame(height: 44)` | `Frame { height: 44, ..NATURAL }` | `NATURAL.height(44)` | `frame!(height: 44)` |
| fill the width, leading | `.frame(maxWidth: .infinity, alignment: .leading)` | `Frame { max_width: INFINITY, alignment: Alignment2D::LEADING, ..NATURAL }` | `NATURAL.max_width(INFINITY).alignment(Alignment2D::LEADING)` | `frame!(max_width: INFINITY, alignment: Alignment2D::LEADING)` |
| at least 44 tall | `.frame(minHeight: 44)` | `Frame { min_height: 44, ..NATURAL }` | `NATURAL.min_height(44)` | `frame!(min_height: 44)` |
| at most 300 wide | `.frame(maxWidth: 300)` | `Frame { max_width: 300, ..NATURAL }` | `NATURAL.max_width(300)` | `frame!(max_width: 300)` |
| fill both | `.frame(maxWidth: .infinity, maxHeight: .infinity)` | `Frame { max_width: INFINITY, max_height: INFINITY, ..NATURAL }` | `NATURAL.max_width(INFINITY).max_height(INFINITY)` | `frame!(max_width: INFINITY, max_height: INFINITY)` |

A written-out frame ends with `..NATURAL`: a field added later then breaks no
app. The built and labelled forms are the same value, carried in a type that
says which layout it needs: [`modified::FixedFrame`](#modifiedfixedframe) while only sizes and
the alignment are set, [`modified::BoundedFrame`](#modifiedboundedframe) once a least or a most
is. An app whose frames are all fixed links only the fixed layout.

How it measures, on each axis, as SwiftUI's does:

- **Fixed.** The size is what the child is offered and what the frame is. A
  child bigger than that overflows it about the alignment; nothing is clipped.
- **Natural.** The frame passes its offer on and is the child's size.
- **At least, at most.** The child is offered the frame's offer, kept between
  the two. The frame is the child's size, raised toward the offer by a least
  and lowered toward it by a most, and kept between them: a most of
  [`INFINITY`] makes it all the offer, a most of 300 the offer up to 300.
  Under a scroll view's [`INFINITY`](#infinity) offer there is no
  room to take, and the child's size stands in for it.
- The child is placed by `alignment`, centred unless set, and its touch
  targets move with it.
- A frame always counts towards its stack's extent across, even around a
  `Spacer`. It hides the flexibility of what it holds, and is flexible itself
  exactly when a most is [`INFINITY`].

**Example — two glyphs in square tap zones**

```rust
use xpui::prelude::*;
use xpui::Divider;

# xpui::testing::install();
let square = NATURAL.width(44).height(44);
let comparison: VStack<()> = vstack![8;
    hstack![0; Text::new("-"), Text::new("+")],
    Divider::new(),
    hstack![0;
        Modifiers::<()>::frame(Text::new("-"), square),
        Modifiers::<()>::frame(Text::new("+"), square),
    ],
];
```

**Example — one axis fixed, and a child larger than the frame**

```rust
use xpui::prelude::*;
use xpui::Size;
use xpui::testing::Node;

# xpui::testing::install();
let offered = Size::new(480, 800);
let mut text = Text::new("Battery");
Node::<()>::measure(&mut text, offered);
let natural = Node::<()>::size(&text);

let mut row_height = Modifiers::<()>::frame(Text::new("Battery"), NATURAL.height(44));
Node::<()>::measure(&mut row_height, offered);
assert_eq!(Node::<()>::size(&row_height), Size::new(natural.width, 44), "the width stays natural");

let mut too_short = Modifiers::<()>::frame(Text::new("Battery"), NATURAL.height(4));
Node::<()>::measure(&mut too_short, offered);
assert_eq!(Node::<()>::size(&too_short), Size::new(natural.width, 4), "the child overflows it");
```

**Example — a title that takes the rest of its row**

```rust
use xpui::prelude::*;
use xpui::{Alignment2D, Size};
use xpui::testing::Node;

# xpui::testing::install();
let title = Modifiers::<()>::frame(
    Text::new("Dune"),
    frame!(max_width: INFINITY, alignment: Alignment2D::LEADING),
);
let mut row: HStack<()> = hstack![8; title, Text::new("412")];
Node::<()>::measure(&mut row, Size::new(480, 800));
assert_eq!(Node::<()>::size(&row).width, 480, "the title takes what the number leaves");
```

**The frame is checked when it is built.** A written-out frame needs its
`..NATURAL`, and only XPUI can make what it stands for. Anything else is not
a frame: the compiler says "`{integer}` is not a frame: write `Frame { width:
.., ..NATURAL }`, `NATURAL.width(..)` or `frame!(width: ..)`". A label or a
field that is not one of the frame's is refused with the name it is closest
to. The refusals are compiled, in `Frame`'s own documentation.

### Building a frame

#### `Frame::width`

Exactly `width` wide.

```text
pub const fn width(self, width: i32) -> FixedFrame
```

#### `Frame::height`

Exactly `height` tall.

```text
pub const fn height(self, height: i32) -> FixedFrame
```

#### `Frame::alignment`

The child placed by `alignment` in a frame of another size.

```text
pub const fn alignment(self, alignment: Alignment2D) -> FixedFrame
```

#### `Frame::min_width`

At least `min_width` wide.

```text
pub const fn min_width(self, min_width: i32) -> BoundedFrame
```

#### `Frame::max_width`

At most `max_width` wide; [`INFINITY`] takes all the width offered.

```text
pub const fn max_width(self, max_width: i32) -> BoundedFrame
```

#### `Frame::min_height`

At least `min_height` tall.

```text
pub const fn min_height(self, min_height: i32) -> BoundedFrame
```

#### `Frame::max_height`

At most `max_height` tall; [`INFINITY`] takes all the height offered.

```text
pub const fn max_height(self, max_height: i32) -> BoundedFrame
```

**See also:** [`Modifiers::frame`](#modifiersframe), [`modified::Padding`](layout.md#modifiedpadding), [`modified::Tappable`](#modifiedtappable)

## `modified::FixedFrame`

A frame that fixes sizes only: what `NATURAL.width(..)`, `.height(..)` and `.alignment(..)` make. Its layout is the smallest.

```text
pub struct FixedFrame(Frame)
```

It links nothing of the least-and-most rule. A
`min_*` or `max_*` on it makes a [`modified::BoundedFrame`](#modifiedboundedframe).

#### `modified::FixedFrame::width`

Exactly `width` wide.

```text
pub const fn width(self, width: i32) -> FixedFrame
```

#### `modified::FixedFrame::height`

Exactly `height` tall.

```text
pub const fn height(self, height: i32) -> FixedFrame
```

#### `modified::FixedFrame::alignment`

The child placed by `alignment` in a frame of another size.

```text
pub const fn alignment(self, alignment: Alignment2D) -> FixedFrame
```

#### `modified::FixedFrame::min_width`

At least `min_width` wide.

```text
pub const fn min_width(self, min_width: i32) -> BoundedFrame
```

#### `modified::FixedFrame::max_width`

At most `max_width` wide; [`INFINITY`] takes all the width offered.

```text
pub const fn max_width(self, max_width: i32) -> BoundedFrame
```

#### `modified::FixedFrame::min_height`

At least `min_height` tall.

```text
pub const fn min_height(self, min_height: i32) -> BoundedFrame
```

#### `modified::FixedFrame::max_height`

At most `max_height` tall; [`INFINITY`] takes all the height offered.

```text
pub const fn max_height(self, max_height: i32) -> BoundedFrame
```

## `modified::BoundedFrame`

A frame with a least or a most size: what any `min_*` or `max_*` method makes. It lays out by SwiftUI's whole rule.

```text
pub struct BoundedFrame(Frame)
```

[`Frame`](#frame) says how it measures.

#### `modified::BoundedFrame::width`

Exactly `width` wide.

```text
pub const fn width(self, width: i32) -> BoundedFrame
```

#### `modified::BoundedFrame::height`

Exactly `height` tall.

```text
pub const fn height(self, height: i32) -> BoundedFrame
```

#### `modified::BoundedFrame::alignment`

The child placed by `alignment` in a frame of another size.

```text
pub const fn alignment(self, alignment: Alignment2D) -> BoundedFrame
```

#### `modified::BoundedFrame::min_width`

At least `min_width` wide.

```text
pub const fn min_width(self, min_width: i32) -> BoundedFrame
```

#### `modified::BoundedFrame::max_width`

At most `max_width` wide; [`INFINITY`] takes all the width offered.

```text
pub const fn max_width(self, max_width: i32) -> BoundedFrame
```

#### `modified::BoundedFrame::min_height`

At least `min_height` tall.

```text
pub const fn min_height(self, min_height: i32) -> BoundedFrame
```

#### `modified::BoundedFrame::max_height`

At most `max_height` tall; [`INFINITY`] takes all the height offered.

```text
pub const fn max_height(self, max_height: i32) -> BoundedFrame
```

## `NATURAL`

Every size unset and the child centred: a frame that changes nothing, where the builder starts and how a written-out [`Frame`] ends.

```text
pub const NATURAL: Frame
```

## `INFINITY`

A bound beyond any screen, SwiftUI's `.infinity`.

```text
pub const INFINITY: i32
```

`max_width: INFINITY` takes all the width a frame is offered, and a most of it
makes a frame flexible in a stack.

Sixteen million pixels, more than any real content reaches. A
[`ScrollView`](layout.md#scrollview) offers it to its content. A view of your own that
hosts content of any height offers it too.

It is not `i32::MAX`, and the difference matters. A few views echo the height
they were offered straight back, `Spacer`, `Modal` and a nested `ScrollView`
among them, and a stack adds that to its siblings. With `i32::MAX` that
overflows: a panic in a debug build, and a *negative* height or a scroll offset
of two billion in a release one.

```rust
use xpui::{Size, Spacer, Text, INFINITY, VStack, View, vstack};
use xpui::testing::Node;

# xpui::testing::install();
let mut column: VStack<()> = vstack![8; Text::new("Title"), Spacer::new(), Text::new("Footer")];
column.measure(Size::new(480, INFINITY));
assert_eq!(column.size().height, INFINITY, "the spacer took it all, and nothing overflowed");
```

**See also:** [`ScrollView`](layout.md#scrollview), [`NATURAL`](#natural)

## `frame!`

A [`Frame`] in labels, the rest unset: `frame!(width: 44, max_height: INFINITY)` is `NATURAL.width(44).max_height(INFINITY)`. A label is a field's name.

```text
macro_rules! frame
```

```text
frame!(label: value, label: value, …)
```

One that is not is refused with the name it is closest to.


## `modified::Flexible`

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
use xpui::{HStack, Modifiers, Size, Text, View, hstack};
use xpui::testing::Node;

# xpui::testing::install();
let mut text = Text::new("Battery");
Node::<()>::measure(&mut text, Size::new(480, 800));

let mut row: HStack<()> = hstack![0; Modifiers::<()>::flexible(Text::new("Battery"))];
row.measure(Size::new(480, 800));
assert_eq!(row.size().width, Node::<()>::size(&text).width);
```

## `modified::Tappable`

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
| [`accepting`](#modifiedtappableaccepting) | which kinds of input it answers | a tap, and focus with Confirm |

The view's own touch targets are declared before the tappable's, so wrapping a
container still resolves a touch to the innermost control when both cover the
point. A tappable is as flexible as its child. It is a view only when `M` is
`Clone`, because the message is cloned each time it is sent.

**Example — the two ways to respond**

```rust
use xpui::{Modifiers, Text};

#[derive(Clone, Copy)]
enum Msg {
    Decrement,
    ShowContextMenu,
}

# xpui::testing::install();
Text::new("-").on_tap(Msg::Decrement);
Text::new("Wi-Fi").on_long_press(Msg::ShowContextMenu);
```

**Example — the accepted input replaced**

```rust
use xpui::{InputMask, Modifiers, Text};

# xpui::testing::install();
// A tap target and no focus stop on every board, keys or none.
let close = Text::new("Close").on_tap(()).accepting(InputMask::TAP);
```

### Choosing the input

#### `modified::Tappable::accepting`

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

## `modified::BackTap`

A view whose touch acts as the Back key: built by `on_touch_back`.

```text
pub struct BackTap<V>
```

Built by [`on_touch_back`](#modifierson_touch_back). Its target grows to the
theme's minimum touch size as a tappable's does, and it is as flexible as its
child.

## `modified::Adjustable`

A view that is one adjustable focus stop: built by `adjustable`.

```text
pub struct Adjustable<V, M>
```

Built by [`adjustable`](#modifiersadjustable). `Slider` and `Stepper` are each
one, over their header line and their track or glyph row.

## Composing views

The modifiers below wrap a view in one of the types after them. Each is
reached as a method on any view, so a tree reads as a chain.

#### `Modifiers::padding`

Inset this view: `.padding(8)` on every edge, or `.padding(Insets { top: 4, ..Insets::ZERO })` by an amount per edge.

```text
fn padding<'a>(self, insets: impl Into<Insets>) -> Padding<'a, M> where Self: 'a, M: 'static,
```

#### `Modifiers::padding_edges`

Inset this view by `amount` on `edges` and nothing on the others: `.padding_edges(Edges::HORIZONTAL, 10)`.

```text
fn padding_edges<'a>(self, edges: Edges, amount: i32) -> Padding<'a, M> where Self: 'a, M: 'static,
```

[`Edges`](geometry.md#edges) are joined with `|`:
`.padding_edges(Edges::TOP | Edges::LEADING, 4)`. Leading is the left and
trailing the right.

#### `Modifiers::margin`

Room round this view, outside everything it draws: its outline, its focus ring, its tap area. It is the same node as [`padding`](#modifierspadding), written last; space it adds takes no taps, and no [`border`](#modifiersborder) reaches past it.

```text
fn margin<'a>(self, insets: impl Into<Insets>) -> Padding<'a, M> where Self: 'a, M: 'static,
```

A margin costs nothing a padding does not: it is a padding, named for where
it is written. `.on_tap(m).margin(8)` keeps the control's tap area where the
control is, and a touch in the margin reaches nothing.

#### `Modifiers::margin_edges`

Room on `edges` of this view, `amount` wide: [`margin`](#modifiersmargin) on some edges, the same node as [`padding_edges`](#modifierspadding_edges).

```text
fn margin_edges<'a>(self, edges: Edges, amount: i32) -> Padding<'a, M> where Self: 'a, M: 'static,
```

#### `Modifiers::background`

Paint `shape` behind this view, at its bounds: filled in an ink (`Ink::Black`),
outlined (`Paint::Stroke(2, Ink::Black)`), or not at all (`Paint::None`), so a style chosen
at run time is one modifier.

```text
fn background(self, shape: Shape, paint: impl Into<Paint>) -> Decorated<impl Node<M>>
```

#### `Modifiers::border`

Outline this view's bounds in a rectangle `width` pixels wide, in ink; or, on a view with an outline of its own (a group box, a bordered button, a badge, a `background` drawn with [`Paint::Stroke`](#paint)), draw that outline `width` wide instead, `0` for none. A padding, a margin, a frame or a stack between them ends its reach, and the nearest border wins.

```text
fn border(self, width: i32) -> Bordered<impl Node<M>>
```

| Draws | Written |
|---|---|
| A rectangle 2 pixels wide round the text. | `Text::new("a").border(2)` |
| The box's own rounded outline, 3 pixels wide. | `GroupBox::new("Wi-Fi", body).border(3)` |
| The box with no outline. | `GroupBox::new("Wi-Fi", body).border(0)` |
| A bordered button's capsule, 1 pixel wide. | `Button::new("OK", m).border(1)` |
| The box's own outline, and a rectangle round the padding. | `GroupBox::new(…).padding(4).border(2)` |

For a shape other than a rectangle, outline it with
[`background`](#modifiersbackground): `.background(Shape::Capsule, Paint::Stroke(2, Ink::Black))`.

#### `Modifiers::border_edges`

Draw a line `width` pixels wide, in ink, inside each of `edges` of this view's bounds: `.border_edges(Edges::BOTTOM, 1)` underlines it. The lines are always added; an outline of the view's own is left as it is.

```text
fn border_edges(self, edges: Edges, width: i32) -> EdgeBordered<impl Node<M>>
```

#### `Modifiers::line_width`

Draw this view's lines `width` pixels wide where they set no width of their own: a [`Path`](shapes.md#path) with no [`stroke`](shapes.md#pathstroke), a bar button's glyph. Where none is set, the theme's [`Stroke`](theme.md) is in force; the nearest `line_width` wins. Shapes, outlines and borders keep the widths they name.

```text
fn line_width(self, width: i32) -> Stroked<impl Node<M>>
```

An app that never writes `.line_width` links none of it. A `Path`'s own
`stroke(width)` is the path's width, and wins over any `line_width` round it.

### Edges, padding, margin and borders, beside SwiftUI

| SwiftUI | XPUI |
|---|---|
| `.padding()` | No default amount: name one, `.padding(8)`. |
| `.padding(8)` | `.padding(8)` |
| `.padding(.top, 4)` | `.padding_edges(Edges::TOP, 4)` |
| `.padding(.horizontal, 10)` | `.padding_edges(Edges::HORIZONTAL, 10)` |
| `.padding([.top, .leading], 4)` | `.padding_edges(Edges::TOP \| Edges::LEADING, 4)` |
| `.padding(EdgeInsets(top: 1, leading: 4, bottom: 3, trailing: 2))` | `.padding(Insets { top: 1, left: 4, bottom: 3, right: 2 })` |
| A padding written last, for room outside | `.margin(8)`, `.margin_edges(Edges::VERTICAL, 8)` |
| `.border(Color.black, width: 2)` | `.border(2)`, in ink |
| No border on a bordered view | `.border(0)` |
| `.overlay(Rectangle().frame(height: 1), alignment: .bottom)` | `.border_edges(Edges::BOTTOM, 1)` |
| The members of `Edge.Set`: `.top`, `.leading`, `.bottom`, `.trailing`, `.horizontal`, `.vertical`, `.all` | `Edges::TOP`, `LEADING`, `BOTTOM`, `TRAILING`, `HORIZONTAL`, `VERTICAL`, `ALL` |
| One edge, `Edge.top` | No separate type: `Edges::TOP` is a set of one. |
| `.environment(\.layoutDirection, .rightToLeft)` | None: leading is always the left. |

#### `Modifiers::overlay`

Lay `view` over this one, centred and offered this one's size: a badge on an icon, a figure on a ring. This view decides the size. To put a dialog over a whole screen, use `NavigationScreen::cover`.

```text
fn overlay<O: View<M>>(self, view: O) -> Overlay<impl Node<M>, impl Node<M>>
```

The overlay never grows the view under it, and is placed centred unless its
[`modified::Overlay::align`](#modifiedoverlayalign) says otherwise. It belongs to that view: it
moves and scrolls with it. For a dialog over the whole screen, which stays put
and leaves the rest of the screen dead, see
[`NavigationScreen::cover`](navigation.md#navigationscreencover), which
compares the two.

#### `Modifiers::focus_ring`

Mark this view while something inside it holds the key focus, in the selection style in force: the highlight unless one is set.

```text
fn focus_ring(self) -> FocusRing<impl Node<M>>
```

#### `Modifiers::selection_style`

Mark every selection in this view, focus rings, buttons and tabs alike, in `style` rather than the theme's: at a screen's root, the whole screen's.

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

#### `Modifiers::visible`

Show this view only while `condition` holds: when it does not, the view and its space go, as a plain `if` in a body would leave it out, kept in the chain: `element.border(1).visible(shown)`.

```text
fn visible(self, condition: bool) -> Option<Self>
```

It is an `Option` of the view, so a [stack](stacks.md#vstackpush) pushes
nothing for it, not even a gap, and focus and taps pass it by. Write it
last: a modifier after it wraps the `Option`, and a padding keeps its room
round nothing.

| Want | SwiftUI | XPUI |
|---|---|---|
| The view gone, and its space with it | `if shown { view }` | `if` in the body, or `view.visible(shown)` in the chain |
| The view's space kept, nothing drawn | `view.opacity(0)`, or `.hidden()`, which takes no condition | not offered: XPUI keeps a blank only inside its own components |

`.visible` removes the space because that is what leaving a view out means
everywhere else in XPUI: `push_if`, `push(None)` and an `if` in a body all
take the room with the view. On e-paper a blank that keeps its room would
save a repaint of the row round it, and XPUI's own components that need one,
such as `ProgressView`'s figure, keep it inside.

```rust
use xpui::prelude::*;

# xpui::testing::install();
# let unread = 0;
// A count beside the title only while there is one.
let _row: HStack<()> = HStack::new(8)
    .push(Text::new("Inbox"))
    .push(Text::new("new").border(1).visible(unread > 0));
```

#### `Modifiers::confirmation_dialog`

Lay a confirmation dialog over this view while `presented` holds: a choice sends `on_select(index)`, and Back or a tap outside it sends `on_dismiss`.

```text
fn confirmation_dialog<'a, S: Into<Cow<'a, str>>>(self, presented: bool, title: impl Into<Cow<'a, str>>, choices: impl IntoIterator<Item = S>, on_select: fn(usize) -> M, on_dismiss: M) -> ConfirmationDialog<'a, Self, M> where M: Clone,
```

### Placing the child

#### `Modifiers::describe`

Report this view for tests (the `inspect` feature) as `description` says;
without the feature the view is left as it was.

```text
fn describe(self, description: Description) -> impl View<M>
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
fn background_view<B: View<M>>(self, view: B) -> Overlay<impl Node<M>, impl Node<M>>
```

#### `Modifiers::when_focused`

Paint `look` in this view's place while something inside it holds the key
focus: a card inverted when it is the one Confirm would open.

```text
fn when_focused<L: View<M>>(self, look: L) -> Focused<impl Node<M>, impl Node<M>>
```

## `modified::Decorated`

A view with a shape filled behind it, or outlined over its edge.

```text
pub struct Decorated<V>
```

### Members

#### `modified::Decorated::background`

`child` with `shape` filled in `ink` behind it.

```text
pub fn background(child: V, shape: Shape, ink: Ink) -> Self
```

#### `modified::Decorated::border`

`child` with `shape` outlined `width` pixels wide over its edge: nothing at all
for a width of 0 or less.

```text
pub fn border(child: V, shape: Shape, width: i32) -> Self
```

#### `modified::Decorated::ink`

The ink the shape is painted in.

```text
pub fn ink(mut self, ink: Ink) -> Self
```

#### `modified::Decorated::painted`

`child` with `shape` painted behind it as `paint` says.

```text
pub fn painted(child: V, shape: Shape, paint: Paint) -> Self
```

#### `modified::Decorated::behind`

The outline drawn before the view rather than after it.

```text
pub fn behind(self) -> Self
```

## `modified::Bordered`

A view outlined `width` pixels wide over its bounds, or its own outline restyled to `width`; made by [`border`](#modifiersborder).

```text
pub struct Bordered<V>
```

While its child draws, it offers its width. The first outline of the child's
own that it reaches, at the child's bounds, takes the width and draws at it;
if none does, it draws a rectangle itself. A view that moves or resizes what
it holds (a stack, a padding, a margin, a frame) ends the offer.

## `modified::EdgeBordered`

A view with a line `width` pixels wide inside each of `edges`; made by [`border_edges`](#modifiersborder_edges).

```text
pub struct EdgeBordered<V>
```

## `modified::Stroked`

A view whose lines are drawn `width` pixels wide where they set no width of their own; made by [`line_width`](#modifiersline_width).

```text
pub struct Stroked<V>
```

The width in force is set while the view draws and put back after, so the
nearest `stroke` wins and a sibling never sees it.

## `modified::Overlay`

A view with another laid over it, offered the first one's size and placed by an [`Alignment2D`], centred unless told otherwise.

```text
pub struct Overlay<V, O>
```

### Members

#### `modified::Overlay::align`

Places the overlay by `alignment`.

```text
pub fn align(mut self, alignment: Alignment2D) -> Self
```

#### `modified::Overlay::behind`

Drawn behind the view rather than over it.

```text
pub fn behind(self) -> Self
```

## `modified::FocusRing`

A view marked while something inside it holds the key focus.

```text
pub struct FocusRing<V>
```

### Members

#### `modified::FocusRing::shape`

The mark's shape, a rounded rectangle unless this is called.

```text
pub fn shape(mut self, shape: Shape) -> Self
```

It is drawn in the [`SelectionStyle`](#selectionstyle) in force, the
highlight unless one is set: a fill goes behind the view, an outline over it.

#### `modified::FocusRing::reported`

Whether the mark reports itself (`focus`) to tests: a component that reports
its own focus says no.

```text
pub fn reported(self, reported: bool) -> Self
```

## Marking a selection

Everything that shows a selection draws it in one
[`SelectionStyle`](#selectionstyle): a [`modified::FocusRing`](#modifiedfocusring), a focused
[`Button`](buttons.md#button) or [`TabBar`](pages.md#tabbar) cell,
a view the app marks with [`.selected(is)`](#modifiersselected), and a
[`Grid`](grids.md#grid)'s cursor once
[`mark_selection`](grids.md#gridmark_selection) is called. The default is
the [highlight](#selectionstylehighlight): light grey
filled behind the focused control, in its shape, its words black on top, and
no ring. An app keeps the ring, or sets any style, for all of its screens with
[`App::selection_style`](app.md#appselection_style); otherwise the theme's
is the app's: it answers
[`ThemeMetric::Selection`](theme.md#thememetric) and `SelectionOffset`, and
0 for both, as xpui-chrome's `Metrics` does, is the highlight. A screen sets
its own with [`.selection_style(style)`](#modifiersselection_style) at its
root, and part of a screen for that part; the nearest one round a view wins.
A theme-drawn [`List`](lists.md#list) marks its row the host's way and takes
no style: xpui-chrome's is the same highlight.

The key focus and the app's selection are two things. The focus is where
Confirm goes; on a board without keys a screen has none, and no mark. The
app's selection, the current row of a launcher, say, is the app's state:
`.selected(is)` shows it on every board, and
[`.selected_in(is, style)`](#modifiersselected_in) in a style it carries,
leaving the one in force, and so the focus of the controls round it, as it is.
Art no style describes draws its
own mark from the raw focus with [`.focus_mark(draw)`](#modifiersfocus_mark),
over a style of [`none`](#selectionstylenone) so a component's own mark
stays away; a grid cell reads [`GridCell::selected`](grids.md#gridcell).

A styled mark reports itself as `selection`, with its `fill` and `stroke`
inks (`none` for none), its `width` and its `offset` as drawn, one number
or four (top, right, bottom, left); a focus ring with no style set, in the
highlight, reports as the ring did before it, as `focus` and a button's
`focused=yes`, and a selected view as `selected`.

```rust
use xpui::prelude::*;
use xpui::SelectionStyle;

# xpui::testing::install();
# let current = true;
// A screen's style, set at its root: a grey band behind what is selected.
let band = SelectionStyle::filled(Ink::Grey);
// The current row, marked on every board.
let row = Modifiers::<u8>::padding(Text::new("Recents"), 8).selected(current);
let _root = VStack::new(8).push(row).selection_style(band);

// One cell: a frame 5 px wide inside its bounds, its focus alone.
let frame = SelectionStyle::none().stroke(5, Ink::Black).shape(Shape::Rect);
let _cell = Modifiers::<u8>::frame(Text::new("7"), NATURAL.width(48).height(48))
    .on_tap(7)
    .focus_ring()
    .selection_style(frame);
```

## `SelectionStyle`

How a selected or focused view is marked: a fill behind it, an outline over it, both, or nothing.

```text
pub struct SelectionStyle
```

Start from [`highlight`](#selectionstylehighlight), the default,
[`ring`](#selectionstylering), [`filled`](#selectionstylefilled) or
[`none`](#selectionstylenone) and change what differs. A fill is drawn
before the view, so the view's text stands on it; an outline after it. The
mark never reaches more than 7 px outside the view, the room a layout keeps
round a control, so it stays 2 px clear of any rule; inside a
[`Grid`](grids.md#grid) it stays clear of the grid's rules too, and in a
[`TabBar`](pages.md#tabbar) 2 px below the bar's line. A fill behind a view
solid in ink, a [`Prominent`](buttons.md#buttonstyle) button or a
[`TagList`](buttons.md#taglist) tag that is on, would not show, so it goes
round it instead, those 7 px out where the ring would be.

### Presets

#### `SelectionStyle::highlight`

The highlight, the default: [`Ink::LightGrey`] filled behind the view, over its bounds and in its shape, with no outline, its content black on top.

```text
pub const fn highlight() -> Self
```

Light grey is the backend's: dessen's is its own `DSN_LIGHT_GRAY`, and
embedded-graphics inks a quarter of the points, so black words, the small
face's too, stay legible over it.

#### `SelectionStyle::none`

No mark at all: for a view that draws its own with [`focus_mark`](crate::Modifiers::focus_mark), or a start to add a fill or a stroke to.

```text
pub const fn none() -> Self
```

#### `SelectionStyle::ring`

The focus ring: 3 pixels of ink, 4 pixels outside the view, following its shape.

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

The mark's outer edge `offset` outside the view's bounds, side by side: `Insets::all(2)` is 2 pixels on every side; negative, inside them. At most 7 on any side.

```text
pub const fn offset(mut self, offset: Insets) -> Self
```

The ring's is `Insets::all(7)`: 4 px of space and its 3 px stroke. Like
[`padding`](#modifierspadding), an [`Insets`](geometry.md#insets) says each
side; unlike it, the amount is not `impl Into<Insets>`, so a `const` style
still builds.

### A theme's style

#### `SelectionStyle::metric`

What a theme answers for `metric` to make this its style: [`Selection`](theme.md#thememetric) and [`SelectionOffset`](theme.md#thememetric) carry it between them, and every other metric is 0. A theme that answers 0 for both keeps the highlight.

```text
pub fn metric(self, metric: ThemeMetric) -> i32
```

A backend answers the two from `Chrome::metric`, as every theme value;
xpui-chrome's `Metrics` answers 0 for both.

```rust
use xpui::{Ink, SelectionStyle, ThemeMetric};

// A theme that marks a selection with a grey band.
const BAND: SelectionStyle = SelectionStyle::filled(Ink::Grey);
fn metric(metric: ThemeMetric) -> i32 {
    match metric {
        ThemeMetric::Selection | ThemeMetric::SelectionOffset => BAND.metric(metric),
        // ...the theme's other answers.
        _ => 0,
    }
}
# assert_ne!(metric(ThemeMetric::Selection), 0);
```

### For a backend

#### `SelectionStyle::current`

The style in force: the nearest [`selection_style`](crate::Modifiers::selection_style) round what is painting, else [`App::selection_style`](crate::App::selection_style), else the theme's, else the highlight. For a backend that draws a selection of its own, such as a list row, in the app's style.

```text
pub fn current() -> SelectionStyle
```

xpui-chrome's list rows read it, so an app that keeps the ring gets the
ring round its selected row, and one that keeps the highlight its grey.

```rust
use xpui::testing::{self, TestHost};
use xpui::{Rect, SelectionStyle, Shape};

testing::install();
testing::reset();
let row = Rect::new(0, 40, 400, 60);
let style = SelectionStyle::current();
style.draw_background(&TestHost, row, Shape::Rounded(6));
// ...the row's words...
style.draw_overlay(&TestHost, row, Shape::Rounded(6));
assert_eq!(style, SelectionStyle::highlight(), "no style set");
```

#### `SelectionStyle::draw_background`

This style's fill on `canvas`, behind a selected view at `bounds` shaped `shape`, before the view paints; nothing for a style with no fill. The mark grows by the style's offset, at most 7 pixels.

```text
pub fn draw_background(&self, canvas: &(impl Surface + ?Sized), bounds: Rect, shape: Shape)
```

#### `SelectionStyle::draw_overlay`

This style's outline on `canvas`, over a selected view at `bounds` shaped `shape`, after the view paints; nothing for a style with no outline, the highlight among them. Reports nothing: what a backend draws is its own.

```text
pub fn draw_overlay(&self, canvas: &(impl Surface + ?Sized), bounds: Rect, shape: Shape)
```

The canvas comes first, as in [`host::raster::fill_shape`](canvas-and-chrome.md#hostrasterfill_shape): a
backend paints on what it was handed, never on the installed host.

## `modified::SelectionStyled`

A view whose selections, and those of everything inside it, are marked in a style of its own.

```text
pub struct SelectionStyled<V>
```

## `modified::Selected`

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

## `modified::SelectedIn`

A view marked in a style of its own while the app says it is selected, whatever style is in force round it.

```text
pub struct SelectedIn<V>
```

As [`modified::Selected`](#modifiedselected), on every board, but the style travels with the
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

## `modified::FocusMark`

A view that hands whether something inside it holds the key focus to a drawing of its own, over the view, every time it paints.

```text
pub struct FocusMark<V, F>
```

For game art whose selection no style describes: a dot in a cell, a thicker
outline on a die. A screen never sees focus, so this is where a mark learns
it. It reports `focus` with `mark=own` while focused.

```rust
use xpui::prelude::*;
use xpui::{Pen, Rect};

# xpui::testing::install();
let _cell = Modifiers::<u8>::frame(Text::new("4"), NATURAL.width(60).height(60))
    .on_tap(4)
    .focus_mark(|pen: &Pen, bounds: Rect, focused: bool| {
        if focused {
            let (x, y) = (bounds.x() + bounds.width() / 2, bounds.y() + bounds.height() / 2);
            pen.fill(Rect::new(x - 4, y - 4, 8, 8), Shape::Rect, Ink::Black);
        }
    });
```

## `modified::ConfirmationDialog`

A view with a [`Modal::confirm`] over it while the screen presents one.

```text
pub struct ConfirmationDialog<'a, V, M>
```

#### `modified::ConfirmationDialog::scrim`

Sets how the whole panel behind the dialog is painted, as
[`Modal::scrim`] does: left as it was ([`Scrim::None`]) unless this
is called.

```text
pub fn scrim(mut self, scrim: Scrim) -> Self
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

## `modified::Focused`

A view and the look it takes while something inside it holds the key focus:
built by `when_focused`.

```text
pub struct Focused<V, L>
```

## `modified::Framed`

A view in a frame: built by [`frame`](#modifiersframe).

```text
pub struct Framed<V: ?Sized, K: Kind>
```

`K` is the layout the frame needs, from its type: you never name it.

## `modified::Compressible`

A view that reports no wider than it is offered, even when its content is
wider: built by `compressible`.

```text
pub struct Compressible<V>
```

## `Description`

What a component reports of itself with the `inspect` feature: its kind, its
label and its state.

Without the feature it is empty, and
[`describe`](#modifiersdescribe) leaves the view as it was.

```text
pub struct Description
```

#### `Description::new`

A component of `kind` (`button`, `badge`) labelled `label`.

```text
pub fn new(kind: &'static str, label: &str) -> Self
```

#### `Description::state`

With `key` reported as `value`.

```text
pub fn state(self, key: &'static str, value: &str) -> Self
```

A description reports at most six states, those XPUI adds for a control's
value, state and focus included; a debug build panics as a seventh is drawn.

#### `Description::value`

With `value` and `max` reported, for a value control: the value is the open
edit's while the keys are on the control, since the screen is not told it until
the edit is confirmed.

```text
pub fn value(self, value: i32, max: i32) -> Self
```

#### `Description::control_state`

With `state` reported after the value, for a value control: `idle`, `focused`
while the keys are on it, or `editing` while an edit is open on it.

```text
pub fn control_state(self) -> Self
```

#### `Description::whole`

Standing for the whole view: what the view's children report is left out, so a
component built of `Text` and shapes reports as one thing.

```text
pub fn whole(self) -> Self
```

A component composed of `Text` and shapes reports each part; with `whole`
it reports once, as what it is, and a test reads it the way the component
was written to be read.

#### `Description::none`

No report, and none from the view's children: a component that reports nothing
of itself, built of parts that would.

```text
pub fn none() -> Self
```

#### `Description::focused_index`

With `focused` reported last, the index of the stop inside that holds the key
focus, counted from 0, or `-1` while none does: which tab of a row of them, when
each is one stop.

```text
pub fn focused_index(self) -> Self
```

#### `Description::focus`

With `focused` reported last, `yes` while something inside holds the key focus.

```text
pub fn focus(self) -> Self
```

## `layout::placement::Placement`

Placing a view at coordinates of the caller's, for what no stack or frame can
say.

```text
pub trait Placement<M>: View<M>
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
