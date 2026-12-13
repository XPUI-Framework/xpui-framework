# Views

Everything a screen's `body` returns is a view: a text, a list, a stack of
them, a modifier around any of them, or a component of your own. A component
is a struct that implements `View` with a `body` that composes other views. It
is built for one frame and dropped.

![A custom battery gauge, an outline with a terminal nub, filled nearly three quarters, beside the text 72%](https://raw.githubusercontent.com/XPUI-Framework/xpui-gallery/main/gallery/tests/screenshots/reference/views_battery.png)

[Writing a component](../writing-a-component.md) is the guide to building
one, and [how a frame runs](../architecture.md) is where the passes fit. This
page is what each piece does.

## Topics

| | |
|---|---|
| [`View`](#view) | . |
| [`AnyView`](#anyview) | . |
| [`Either`](#either) | . |
| [`modified::Mapped`](#modifiedmapped) | . |

## `View`

A description of part of a screen: a built-in primitive, or a component
written as the composition of other views.

```text
pub trait View<M>: Sized
```

`impl View<Msg>` is what a body returns and what every stack, container and
modifier takes: SwiftUI's `some View`, generic over the message its controls
send. A component is the only thing an application writes that stands in a
tree.
XPUI's own components, `Button` and `Badge` among them, are written the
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

impl View<()> for Battery {
    fn body(self) -> impl View<()> {
        let fill = 54 * self.percent.clamp(0, 100) / 100;
        let charge = hstack![0; Rectangle::new().fill(Ink::Black).frame(NATURAL.width(fill).height(22)), Spacer::new()];
        hstack![0;
            charge.padding(3).frame(NATURAL.width(60).height(28)).border(1),
            Rectangle::new().fill(Ink::Black).frame(NATURAL.width(4).height(9)),
        ]
        .align(xpui::Alignment::Center)
    }
}

# xpui::testing::install();
let row: HStack<()> = hstack![12; Battery { percent: 72 }, Text::new("72%")]
    .align(xpui::Alignment::Center);
```

**Example — a control that marks itself while focused**

```rust
use xpui::prelude::*;
use xpui::{Point, Rectangle, Size};
use xpui::testing::Interactions;
use xpui::testing::{self, Node};

/// A 40-pixel swatch that sends `message` when tapped, highlighted while it
/// holds the key focus.
struct Swatch<M> {
    message: M,
}

impl<M: Clone + 'static> View<M> for Swatch<M> {
    fn body(self) -> impl View<M> {
        Rectangle::new()
            .fill(Ink::Grey)
            .frame(NATURAL.width(40).height(40))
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

A type that implements neither is refused with "is not a view for messages
of type …", naming `impl View` as the fix. A body that returns `self`
describes nothing: the impl compiles, but a program that draws it does not,
failing with an overflow (E0275) that names no line of yours.

### Required items

#### `View::body`

What this view is made of. Required: no default.

```text
fn body(self) -> impl View<M>
```

## `AnyView`

A view whose type is erased: views of different shapes in one sequence, or a
branch that returns one of two.

```text
pub struct AnyView<'a, M>(Box<dyn Node<M> + 'a>)
```

Built by [`Modifiers::boxed`](modifiers.md#modifiersboxed). One small allocation each: keep
it for sequences of different types and for more than two branches, and use
[`Either`](#either) for two.

## `Either`

One of two views: what an `if` or a `match` in a body returns when its arms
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

impl View<()> for Cover {
    fn body(self) -> impl View<()> {
        match self.picture {
            Some(picture) => Either::First(picture),
            None => Either::Second(Text::new("No cover")),
        }
    }
}
```

An `Option` is a view too: `None` is no child at all, and leaves no gap
in a stack.

Two arms only. For three or more, box each arm with
[`.boxed()`](modifiers.md#modifiersboxed) into an [`AnyView`](#anyview): an
`Either` nested in another makes a larger image than the allocation it saves.

#### `Either::First`

The first arm's.

#### `Either::Second`

The second arm's.

## `modified::Mapped`

A component's view, with its messages translated into its parent's.

```text
pub struct Mapped<V, N, M, F = fn(N) -> M>
```

Built by [`Modifiers::map`](modifiers.md#modifiersmap), and named only when a function returns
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
use xpui::{Modifiers, Size, Text};
use xpui::testing::{self, Node};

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
let mut mapped = testing::lower(Text::new("182 kB").map(Msg::Units));

Node::<UnitMsg>::measure(&mut plain, Size::new(480, 800));
mapped.measure(Size::new(480, 800));
assert_eq!(mapped.size(), Node::<UnitMsg>::size(&plain));
```

**See also:** [`Modifiers::map`](modifiers.md#modifiersmap), [`View`](#view)

## Re-exports

| | |
|---|---|
| `prelude::frame!` | A `Frame` in labels, the rest unset: `frame!(width: 44, max_height: INFINITY)` is `NATURAL.width(44).max_height(INFINITY)`. A label is a field's name. |
| `prelude::hstack!` | A horizontal stack, written the same way as `vstack!`. |
| `prelude::vstack!` | A vertical stack. |
| `prelude::zstack!` | Views laid over one another, the first at the back, written as `vstack!` is. |
