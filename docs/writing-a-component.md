# Writing a component

A component is a struct that implements [`View`](../src/view/mod.rs). It has
one required method, `body`, and builds what it shows out of other elements:
stacks, text, shapes, modifiers and other components. XPUI's own components,
`PushButton` and `Badge` among them, are written the same way, with the same
API.

A component never measures, never places anything by coordinates, and never
walks its children. Layout is the framework's, done by its primitives, and an
application cannot reach them: a type that is not a primitive stands in a
tree only through a `body`. If a body needs a layout XPUI does not have, the
layout is missing from XPUI; ask for it there rather than working round it.

## A component of a screen

Most components belong to one screen and send that screen's messages:

```rust
use xpui::prelude::*;

#[derive(Clone, Copy)]
enum Msg {
    Open(usize),
}

struct Book {
    title: String,
    read: u32,
}

/// One book: its title, how far it is read, and a button that opens it.
struct BookRow<'a> {
    book: &'a Book,
    index: usize,
}

impl View for BookRow<'_> {
    type Message = Msg;

    fn body(self) -> impl Element<Msg> {
        hstack![8;
            Text::new(self.book.title.as_str()),
            Spacer::new(),
            Text::new(xpui::join!(self.book.read, "%")),
            PushButton::new("Open", Msg::Open(self.index)),
        ]
    }
}
```

- **`body` takes `self` by value.** The screen builds a fresh `BookRow` every
  frame and the body consumes it, so a component holds what it shows and
  never what it measured last.
- **It borrows its model.** `book: &'a Book` points into the screen's own
  data; nothing is copied. The tree it builds is gone before the screen is
  next updated, so the borrow never gets in the way.
- **`body` returns `impl Element`**, which is SwiftUI's `some View`: a text, a
  stack, a modified view or another component.

A part of a body written as a free function returns `impl Element<Msg>`,
like a `body`. Naming a stack's type instead, `VStack<'static, Msg>`, makes
it say a lifetime it does not need.

## Using it from a screen

```rust
# use xpui::prelude::*;
# #[derive(Clone, Copy)]
# enum Msg { Open(usize) }
# struct Book { title: String, read: u32 }
# struct BookRow<'a> { book: &'a Book, index: usize }
# impl View for BookRow<'_> {
#     type Message = Msg;
#     fn body(self) -> impl Element<Msg> {
#         hstack![8; Text::new(self.book.title.as_str()), PushButton::new("Open", Msg::Open(self.index))]
#     }
# }
struct Library {
    shelf: Vec<Book>,
    opened: Option<usize>,
}

impl Library {
    /// A part of the body, as a method of the screen's own.
    fn header(&self) -> impl Element<Msg> {
        Text::new(xpui::join!(self.shelf.len(), " books")).bold()
    }
}

impl Screen for Library {
    type Message = Msg;

    fn body(&self) -> impl Element<Msg> {
        vstack![12;
            self.header(),
            ForEach::new(self.shelf.iter().enumerate(), |(index, book)| BookRow { book, index }),
        ]
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Open(index) => self.opened = Some(index),
        }
    }
}
```

The screen is the one place state lives. A tap on the second row's button
sends `Msg::Open(1)`, `update` records it, and the next frame's body shows the
result. `ForEach` builds one row per book and hands them to the stack as its
own children, spaced like any other.

When a component has to keep its model beyond one frame, or a model is shared
by screens, hold it in an `Rc` instead of borrowing it.

| In SwiftUI | Here |
|---|---|
| `some View` | `impl Element<Msg>` |
| `@State` | a field of the screen, changed in `update` |
| `@StateObject` | a model the screen owns as a field, with methods of its own that `update` calls |
| `@ObservedObject`, `@EnvironmentObject` | the model, borrowed by each component that reads it |
| `@Binding` | the value, and the message that changes it: `Toggle::new(…, self.on, …).on_change(Msg::Toggle)` |
| a closure passed to a child | a message value, or an enum variant: see below |

There is no state inside a component. A value a component seems to own, such
as which tab is open, is the screen's, changed by a message.

## Callbacks

Take the simplest that does the job, in this order:

1. **A message value** (`on_open: Msg`): when the row knows nothing the
   message needs. `PushButton::new("Open", Msg::Open(self.index))` is one.
2. **An enum variant** (`on_open: fn(usize) -> Msg`, passed as `Msg::Open`):
   when the component adds what only it knows, such as a value a slider was
   set to. A function pointer costs one word and captures nothing.
3. **A message enum of its own, mapped**: when the component does several
   things. Its parent maps them with `.map(Msg::Pager)`, or with
   `.map_with(index, Msg::Row)` to hand along which row sent them.
4. **A generic `F: Fn(..) -> M`**: only when the callback has to capture
   something a variant cannot carry.

```rust
use xpui::prelude::*;

#[derive(Clone, Copy)]
enum RowMsg {
    Open,
    Remove,
}

#[derive(Clone, Copy)]
enum Msg {
    Row(usize, RowMsg),
}

/// A row's two actions, with messages of its own.
struct Actions;

impl View for Actions {
    type Message = RowMsg;

    fn body(self) -> impl Element<RowMsg> {
        hstack![8;
            PushButton::new("Open", RowMsg::Open),
            PushButton::new("Remove", RowMsg::Remove),
        ]
    }
}

# xpui::testing::install();
let rows: VStack<Msg> = vstack![8;
    Actions.map_with(0, Msg::Row),
    Actions.map_with(1, Msg::Row),
];
```

## A component for any screen

A component meant for many screens, such as one in a shared crate, takes the
message type as a parameter. Rust needs every type parameter used in a
field, so it carries the message in a `PhantomData` and hides it behind
`new`:

```rust
use core::marker::PhantomData;
use xpui::prelude::*;

/// A setting's name and its value, on one line.
struct Setting<M> {
    name: &'static str,
    value: String,
    message: PhantomData<fn() -> M>,
}

impl<M> Setting<M> {
    fn new(name: &'static str, value: impl Into<String>) -> Self {
        Setting { name, value: value.into(), message: PhantomData }
    }
}

impl<M: 'static> View for Setting<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        hstack![12; Text::new(self.name), Spacer::new(), Text::new(self.value).bold()]
    }
}

# xpui::testing::install();
let list: VStack<()> = vstack![8; Setting::new("Wi-Fi", "On")];
```

Inside a stack the message type comes from the stack, so `Setting::new(..)`
needs no annotation there. Standing alone it does: `Setting::<()>::new(..)`.

A component that wraps content of the caller's, such as a card round any
element, takes it as a type parameter `C: Element<M>` and needs the same
`PhantomData<fn() -> M>`, or takes it as an `AnyElement<'a, M>`.

## Choosing what to show

An `Option` is an element; `None` is no child at all, and leaves no gap:

```rust
# use xpui::prelude::*;
# xpui::testing::install();
# let (title, subtitle) = ("Emma", Some("Jane Austen"));
let card: VStack<()> = vstack![4; Text::new(title).bold(), subtitle.map(Text::new)];
```

An `if` or a `match` whose arms build different types returns an `Either`:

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

A style chosen at run time is usually a value, not a branch:
`.background(Shape::Capsule, paint)` takes `Ink::Black`, `Paint::Stroke(2, Ink::Black)`
or `Paint::None`. For more than two shapes, or for a list of different
elements, `.boxed()` erases the type into an `AnyElement`, at one small
allocation each.

## Focus and taps

`on_tap(message)` makes a view tappable and puts it in the key focus order.
`focus_ring()` rings it while it holds the focus, and `when_focused(look)`
paints another look in its place. A body never asks whether it is focused:
focus is known only once the frame's controls are declared, after every body
has run, so the modifiers choose as the frame is painted.

```rust
use xpui::prelude::*;

#[derive(Clone, Copy)]
enum Msg {
    Open(usize),
}

struct Card<'a> {
    title: &'a str,
    index: usize,
}

impl Card<'_> {
    fn look(&self, focused: bool) -> impl Element<Msg> + use<> {
        let (ink, paint) = match focused {
            true => (Ink::White, Paint::Fill(Ink::Black)),
            false => (Ink::Black, Paint::Stroke(1, Ink::Black)),
        };
        Text::new(self.title).foreground(ink).padding(8).background(Shape::Rect, paint)
    }
}

impl View for Card<'_> {
    type Message = Msg;

    fn body(self) -> impl Element<Msg> {
        let focused = self.look(true);
        self.look(false).on_tap(Msg::Open(self.index)).when_focused(focused)
    }
}
```

`+ use<>` says the look borrows nothing from the card. Leave it out and Rust
assumes it borrows `self`, which a body that consumes `self` cannot allow.

## Shapes, and drawing your own

Build a picture out of shapes and frames, as the rest of a body is built:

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
```

Art that no shape describes, such as a chart's curve, a game's board or a
puzzle piece, is drawn on a `Canvas`. Its closure is handed a `Pen` and the
bounds it was given, and its size comes from the modifiers round it, never
from the drawing; whatever is drawn past those bounds is clipped. The pen
fills and strokes shapes and draws lines, triangles and bitmaps, in
`Ink::Grey` where a 1-bit panel needs a dither. It has no text: a label is a
`Text` in the body, so it is measured, wrapped and reported.

```rust
use xpui::prelude::*;
use xpui::{Canvas, Pen, Rect};

/// A die's face: its pips, drawn as dots.
struct Die {
    pips: u8,
}

impl View for Die {
    type Message = ();

    fn body(self) -> impl Element<()> {
        let pips = self.pips;
        Canvas::new(move |pen: &Pen, bounds: Rect| {
            pen.stroke(bounds, Shape::Rounded(6), 2, Ink::Black);
            let third = bounds.width() / 3;
            let dot = |column: i32, row: i32| {
                let (x, y) = (bounds.x() + column * third, bounds.y() + row * third);
                let at = Rect::new(x + third / 3, y + third / 3, third / 3, third / 3);
                pen.fill(at, Shape::Circle, Ink::Black);
            };
            match pips {
                1 => dot(1, 1),
                _ => {
                    dot(0, 0);
                    dot(2, 2);
                }
            }
        })
        .frame(48, 48)
    }
}
```

## Placing by coordinates

Rarely, a view has to sit at a point: a piece on a board, a marker over a
picture. `xpui::layout::placement::Placement` does it, with `.position(x, y)` inside
the room offered and `.offset(dx, dy)` from where the view was laid out. It
is the escape hatch, not the path: it is kept out of the prelude so that its
import shows in review, and a screen that a stack can lay out uses the stack.

## Naming it for tests

A test that reads a screen by name ("the button Open is focused") reads what
each component reports. Report a component of your own with `Report` and
`.report`. Without the `inspect` feature both are nothing, so a shipped app
carries none of it:

```rust
use xpui::prelude::*;
use xpui::Report;

struct Score {
    points: u32,
}

impl View for Score {
    type Message = ();

    fn body(self) -> impl Element<()> {
        let points = xpui::join!(self.points);
        let report = Report::new("score", &points).state("unit", "points");
        Text::new(points).report(report)
    }
}
```

`.focus()` on a report adds `focused=yes|no`, learned the way a focus ring
learns it.

## When the compiler says no

- **"`Gauge` cannot stand in a tree"**: something that is neither a
  primitive nor a `View` was put in a tree. Write `impl View for Gauge`.
  Said of `()`, it is a `body` with nothing in it.
- **"type mismatch resolving `<Row as View>::Message == Msg`"** (E0271): a
  component's messages are not its parent's. Map them, with `.map(Msg::Row)`
  or `.map_with(index, Msg::Row)`.
- **`impl Node<M>` in a signature**, such as
  `Tappable<impl Node<M>, M>` after `.on_tap`: the node is the engine's
  form of an element. Read it as an element; it cannot be named or measured
  outside XPUI.

## Testing it

Drive the screen it lives in with the runtime a device runs, and read what it
reported:

```rust
# #[cfg(feature = "inspect")] {
# use xpui::prelude::*;
# #[derive(Clone, Copy)]
# enum Msg { Open(usize) }
# struct Book { title: String }
# struct BookRow<'a> { book: &'a Book, index: usize }
# impl View for BookRow<'_> {
#     type Message = Msg;
#     fn body(self) -> impl Element<Msg> {
#         hstack![8; Text::new(self.book.title.as_str()), PushButton::new("Open", Msg::Open(self.index))]
#     }
# }
# struct Library { shelf: Vec<Book>, opened: Option<usize> }
# impl Screen for Library {
#     type Message = Msg;
#     fn body(&self) -> impl Element<Msg> {
#         ForEach::new(self.shelf.iter().enumerate(), |(index, book)| BookRow { book, index })
#     }
#     fn update(&mut self, message: Msg) { let Msg::Open(index) = message; self.opened = Some(index); }
# }
use xpui::screen::{Driver, Runtime};
use xpui::{Button, testing};

testing::install();
testing::reset();
let shelf = vec![Book { title: "Emma".into() }, Book { title: "Dune".into() }];
let mut runtime = Runtime::new(Library { shelf, opened: None });
runtime.render();

testing::press(Button::Down);
runtime.loop_();
testing::press(Button::Confirm);
runtime.loop_();
assert_eq!(runtime.screen().opened, Some(1));

testing::reset();
runtime.render();
let focused: Vec<_> = testing::reports()
    .into_iter()
    .filter(|report| report.kind == "button")
    .map(|report| report.prop("focused").map(str::to_owned))
    .collect();
assert_eq!(focused, [Some("no".to_owned()), Some("yes".to_owned())]);
# }
```

Keep what the screen decides out of the body, in plain Rust a unit test
reaches without a renderer: parsing, rules, what a tap changes. The body only
reads the result.
