# Views

Everything a screen's `body` returns is an element: a text, a list, a stack
of them, a modifier around any of them, or a component of your own. A
component is a `View`: a struct whose `body` composes other elements. It is
built for one frame and dropped.

![A custom battery gauge, an outline with a terminal nub, filled nearly three quarters, beside the text 72%](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/views_battery.png)

[Writing a component](../writing-a-component.md) is the guide to building
one, and [how a frame runs](../architecture.md) is where the passes fit. This
page is what each piece does.

## Topics

| | |
|---|---|
| [`View`](#view) | . |
| [`Element`](#element) | . |
| [`AnyElement`](#anyelement) | . |
| [`Either`](#either) | . |
| [`ViewExt`](#viewext) | . |
| [`view::Mapped`](#viewmapped) | . |

## `View`

A component: a description of part of a screen, written as the composition of
other elements.

```text
pub trait View: Sized
```

A component is the only thing an application writes that stands in a tree.
XPUI's own components, `PushButton` and `Badge` among them, are written the
same way. A body composes; it never measures, places by coordinates or walks
its children. Those are the primitives' work, and outside XPUI they cannot be
named.

**Example — a battery gauge**

```rust
use xpui::prelude::*;
use xpui::Rectangle;

/// A battery gauge: an outline, a nub, and a bar as long as the charge.
struct Battery {
    percent: i32,
}

impl View for Battery {
    type Message = ();

    fn body(self) -> impl Element<()> {
        let fill = 54 * self.percent.clamp(0, 100) / 100;
        let charge = hstack![0; Rectangle::new().fill(Ink::Black).frame(fill, 22), Spacer::new()];
        hstack![0;
            charge.padding(3).frame(60, 28).border(Shape::Rect, 1),
            Rectangle::new().fill(Ink::Black).frame(4, 9),
        ]
        .align(xpui::Alignment::Center)
    }
}

# xpui::testing::install();
let row: HStack<()> = hstack![12; Battery { percent: 72 }, Text::new("72%")]
    .align(xpui::Alignment::Center);
```

**Example — a control that rings itself while focused**

```rust
use xpui::prelude::*;
use xpui::{Interactions, Point, Rectangle, Size};
use xpui::testing::{self, Node};

/// A 40-pixel swatch that sends `message` when tapped, ringed while it holds
/// the key focus.
struct Swatch<M> {
    message: M,
}

impl<M: Clone + 'static> View for Swatch<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        Rectangle::new()
            .fill(Ink::Grey)
            .frame(40, 40)
            .on_tap(self.message)
            .focus_ring()
    }
}

testing::install();
let mut swatch = testing::lower(Swatch { message: "ink" });
swatch.measure(Size::new(480, 800));

let mut out = Interactions::new(0); // focus is on the first stop
swatch.interactions(Point::ORIGIN, &mut out);
assert_eq!(out.focusable_count(), 1);
assert!(out.focus_within(0));
```

### Required items

#### `View::Message`

What this view's controls send.

```text
type Message
```

#### `View::body`

What this view is made of.

```text
fn body(self) -> impl Element<Self::Message>
```

## `Element`

Anything that can stand in a tree: a built-in primitive, or a `View`.

```text
pub trait Element<M>: engine::AnElement<M> + Sized
```

`impl Element<Msg>` is what a body returns and what every stack, container
and modifier takes. A primitive is an element, and so is every `View`;
nothing else can be. A type that is neither is refused with "cannot stand in
a tree", naming `View` as the fix.

## `AnyElement`

An element whose type is erased: views of different shapes in one sequence, or
a branch that returns one of two.

```text
pub struct AnyElement<'a, M>(Box<dyn Node<M> + 'a>)
```

Built by [`ViewExt::boxed`](#viewextboxed). One small allocation each: keep
it for sequences of different types and for more than two branches, and use
[`Either`](#either) for two.

## `Either`

One of two elements: what an `if` or a `match` in a body returns when its arms
build different types.

```text
pub enum Either<First, Second>
```

**Example — a cover, or its absence**

```rust
use xpui::prelude::*;
use xpui::Image;

struct Cover {
    picture: Option<Image>,
}

impl View for Cover {
    type Message = ();

    fn body(self) -> impl Element<()> {
        match self.picture {
            Some(picture) => Either::First(picture),
            None => Either::Second(Text::new("No cover")),
        }
    }
}
```

An `Option` is an element too: `None` is no child at all, and leaves no gap
in a stack.

#### `Either::First`

The first arm's.

#### `Either::Second`

The second arm's.

## `ViewExt`

Chainable helpers available on every view.

```text
pub trait ViewExt<M>: Element<M>
```

Implemented for every sized view, so importing the trait is all it takes. The
modifiers that change layout or add a tap, such as `frame` and `on_tap`, are a
separate trait, [`Modifiers`](modifiers.md).

**Example — one stack of different views**

```rust
use xpui::{Divider, Text, VStack, Element, ViewExt};

# xpui::testing::install();
let rows: Vec<xpui::AnyElement<()>> = vec![
    Text::new("Wi-Fi").boxed(),
    Divider::new().boxed(),
    Text::new("Bluetooth").boxed(),
];
let tree: VStack<()> = VStack::new(8).extend(rows);
```

![Wi-Fi and Bluetooth separated by a one-pixel rule, three views of two types in one stack](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/views_boxed.png)

**Example — a component with its own messages**

```rust
use xpui::{Modifiers, Screen, Text, Element, ViewExt, vstack};

#[derive(Clone, Copy)]
enum UnitMsg {
    Cycle,
}

struct Units {
    binary: bool,
}

impl Units {
    /// Tapping the figure cycles the units, a message the screen never sees.
    fn view(&self, bytes: i32) -> impl Element<UnitMsg> + use<> {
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

    fn body(&self) -> impl Element<Msg> {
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
method that returns `impl Element<M>`, as `Units::view` does, composes the same
way as a `View`, and is the short form when nothing needs a type of its own.

> [!NOTE]
> A component may borrow. A stack holds its children for one frame, not for
> `'static`, so `fn view(&self) -> impl Element<M>` can show
> `Text::new(self.label.as_str())` without copying the string. The `+ use<>`
> above says the returned view borrows nothing, which is true because `Text`
> owns the string it was handed; leaving it out costs nothing in a body.

### Provided methods

#### `ViewExt::boxed`

Erase this view's type, for collecting views of different shapes.

```text
fn boxed<'a>(self) -> AnyElement<'a, M> where Self: 'a, M: 'a,
```

The result, an [`AnyElement`](#anyelement), is itself an element, so it goes
anywhere an element goes. Containers take elements by value, and a tree whose
shape is fixed never needs this. It is for a `Vec` of mixed views, or for more
than two branches that build different types; two take [`Either`](#either).

#### `ViewExt::map`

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

**See also:** [`view::Mapped`](#viewmapped), [`Modifiers`](modifiers.md)

#### `ViewExt::map_with`

Translate this view's messages into another type, handing `context` along: the
row a component stands for, so each row's messages say which.

```text
fn map_with<C, P>(self, context: C, convert: fn(C, M) -> P) -> Mapped<impl Node<M>, M, P, impl Fn(M) -> P + Copy + 'static> where C: Copy + 'static, M: 'static, P: 'static,
```

## `view::Mapped`

A component's view, with its messages translated into its parent's.

```text
pub struct Mapped<V, N, M, F = fn(N) -> M>
```

Built by [`ViewExt::map`](#viewextmap), and named only when a function returns
one without `impl View`.

| Parameter | Meaning |
|---|---|
| `V` | The component's view. |
| `N` | The component's message type, what `V` sends. |
| `M` | The parent's message type, what the `Mapped` sends. |

It measures, renders and reports flexibility exactly as `V` does. While
declaring, it collects `V`'s interactions into a table of its own and converts
each trigger into `M`, so every focus stop inside stays a focus stop, in
order.

**Example — the same size, another message type**

```rust
use xpui::{Size, Text, Element, ViewExt};
use xpui::testing::Node;

#[derive(Clone, Copy)]
enum UnitMsg {
    Cycle,
}

#[derive(Clone, Copy)]
enum Msg {
    Units(UnitMsg),
}

xpui::testing::install();
let mut plain = Text::new("182 kB");
let mut mapped = xpui::Element::lower(Text::new("182 kB").map(Msg::Units));

Node::<UnitMsg>::measure(&mut plain, Size::new(480, 800));
mapped.measure(Size::new(480, 800));
assert_eq!(mapped.size(), Node::<UnitMsg>::size(&plain));
```

**See also:** [`ViewExt::map`](#viewextmap), [`View`](#view)

## Re-exports

| | |
|---|---|
| `prelude::hstack!` | A horizontal stack, written the same way as `vstack!`. |
| `prelude::vstack!` | A vertical stack. |
| `prelude::zstack!` | Views laid over one another, the first at the back, written as `vstack!` is. |
