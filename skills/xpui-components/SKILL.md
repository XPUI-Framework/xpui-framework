---
name: xpui-components
description: Use when writing, changing or reviewing UI code built on XPUI (the `xpui` crate) — screens, components (`impl View`), layout, callbacks, focus, drawing and UI tests. Keeps every component small and single-purpose, every body a composition, state in the screen, and business logic out of the UI layer.
---

# Writing XPUI UI

XPUI is SwiftUI's model on a microcontroller. A **screen** owns the state.
Its `body` composes **components**: small structs, each a `View` whose
`body` composes other views. Layout, measuring and painting are the
framework's. Read this before touching any file that implements `View` or
`Screen`, and use the checklist at the end before calling UI work done.

The full guide is `docs/writing-a-component.md` in the `xpui` repository.
The API, item by item, is `docs/reference/views.md`.

## The rules

1. **Every component is a `View` with a `body`.** It is a struct,
   `impl View<Msg> for` it, and `fn body(self) -> impl View<Msg>`, built
   from stacks, text, shapes, modifiers and other components. No body is
   empty, and no body returns `self`. Nothing else can stand in a tree: the
   compiler refuses it with "is not a view for messages of type …".
2. **No hand layout.** A body never measures, never places anything by
   coordinates, never walks its children, and never calls `Renderer`.
   Rows, columns and grids come from `hstack!`, `vstack!`, `zstack!`,
   `Spacer`, `.frame`, `.padding`, `Grid`, `ScrollView` and `List`.
   - If a layout is missing, it is missing from XPUI. Say so, and do not
     work round it.
   - Never enable the `engine` feature in an application. It exists for
     XPUI's own crates.
3. **State lives in the screen, and changes only in `update`.** A component
   holds what it shows: values, a borrow of the model, the messages it
   sends. It never holds what it measured, and never state of its own. A
   value a component seems to own, such as which tab is open, is the
   screen's, changed by a message.
4. **The UI layer is thin.** Parsing, rules, formatting, networking,
   storage and decisions are plain Rust, outside every body: methods on the
   model, which `update` calls, tested without a renderer. A body only reads
   results and turns them into views. Build strings that change rarely
   in `update`, not in `body`, which runs on every frame that carries input,
   and hand the view a `&str` of them: every widget that takes words
   borrows them, and copies none. For short labels, `xpui::join!` builds
   them without `format!`.
5. **One component, one job.** Split a body when it has more than one reason
   to change, or when it repeats a shape. A body over about 25 lines is a
   review question ("is it doing one job?"), not a hard limit. A screen's
   `body` reads as a list of named parts: components, and
   `fn header(&self) -> impl View<Msg>` helpers. A part written as a free
   function returns `impl View<Msg>` too, never a named stack type.
6. **Callbacks, simplest first:**
   1. a message value: `Button::new("Open", Msg::Open(index))`
   2. an enum variant: `on_change: fn(i32) -> Msg`, passed as `Msg::Set`
   3. a message enum of the component's own, mapped by the parent with
      `.map(Msg::Pager)` or `.map_with(index, Msg::Row)`
   4. a generic `F: Fn(..) -> M`, only when a variant cannot carry what is
      captured
7. **Choosing what to show:**
   - `Option<V>` is a view; `None` leaves no gap.
   - Two shapes of branch: `Either::First` / `Either::Second`.
   - Three or more, or a list of different types: `.boxed()`, an `AnyView`;
     never one `Either` nested in another, which makes a larger image.
   - A style chosen at run time is a value, not a branch: `Paint::Fill(ink)`,
     `Paint::Stroke(2, Ink::Black)`, `Paint::None`.
8. **Focus is declared, never asked.** `.on_tap(message)` makes a view
   tappable and focusable. `.focus_ring()` rings it, and
   `.when_focused(look)` swaps its look while focused. A body never asks
   whether it is focused: that is known only after every body has run.
9. **Nothing waits in a body.** What a screen shows is a function of its
   state alone. State changes only in `update` and the lifecycle hooks
   (`on_enter`, `on_cover`, `on_uncover`), and a body reads its fields and
   nothing else: no clock, and no I/O (no network, no file, no device
   call). On dessen these calls look synchronous (the VM is parked while
   they run), which makes a body that calls one look harmless. It is not:
   the body runs on every frame that carries input.
   - Time arrives as a message from `Screen::tick`: read `xpui::millis()`
     there or in `update`, never in a body.
   - A `Cell` or `RefCell` a body writes through `&self` breaks the rule
     by the side door: what it would hold is a field `update` sets.
   - Start a long call from `update`, through a service module.
   - Its result comes back as a message: `Screen::tick` returns it on the
     frame it is ready, and `update` applies it. The runtime repaints after
     every message, so nothing asks for a repaint by hand.
   - Loading and failure are state of the screen, such as an enum
     `Loading | Loaded(T) | Failed(Error)`, which the body renders.
10. **Pictures:** shapes and frames first (`Rectangle`, `Circle`, `Shape`,
   `.border`, `.background`). Art no shape describes goes on a `Canvas`,
   sized by its modifiers, drawn with the `Pen` its closure is handed:
   shapes, lines, triangles and bitmaps, in `Ink::Grey` where a 1-bit panel
   needs a dither. The pen has no text:
   labels are `Text` in the body, so they are measured, wrapped and reported.
11. **Coordinates are the escape hatch.** `xpui::layout::placement::Placement`
    (`.position(x, y)`, `.offset(dx, dy)`) places a view at a point, for a
    piece on a board or a marker over a picture. It is not in the prelude:
    importing it is a review question, and a screen that a stack can lay out
    uses the stack.
12. **Name components for tests.** A component that a test must find
    reports itself with `Description` and `.describe(..)`. Both are nothing
    without the `inspect` feature, so a shipped app carries none of it.
13. **The bar holds a few small glyphs.** `NavigationScreen::toolbar` takes
    at most three `BarButton`s, each a glyph function with a name, and
    `BarButton::help` last; a fourth does not compile. An action with words
    is a `Button` in the screen's body, never in the bar, and nothing in
    the bar is dropped to make room.

## Where code lives

Separation of concerns is the layout of the crate, not only a habit:

| Module | Holds | Imports `xpui`? |
|---|---|---|
| `model/` (or plain modules) | data, rules, parsing, formatting, sub-models with their own `update` | **never** |
| `services/` | I/O: network, storage, device calls, each behind a small function or type | never |
| `components/` | `View`s, one per file or one small group per file | yes |
| `screens/` | `Screen`s: `body` composes components; `update` calls model and service methods | yes |

A sub-model with its own messages, like SwiftUI's `@StateObject`, is owned
by the screen and routed from `update`:
`Msg::Player(message) => self.player.update(message)`. The guide's
"Callbacks" shows the component side, with `.map(Msg::Player)`.

## The shape of a screen

```rust
use xpui::prelude::*;

// The model: plain Rust, no xpui types, tested on its own.
struct Book {
    title: String,
    read: u32,
}

impl Book {
    fn finished(&self) -> bool {
        self.read >= 100
    }
}

#[derive(Clone, Copy)]
enum Msg {
    Open(usize),
}

/// One book: its title, how far it is read, and a button that opens it.
struct BookRow<'a> {
    book: &'a Book,
    index: usize,
}

impl View<Msg> for BookRow<'_> {
    fn body(self) -> impl View<Msg> {
        let done = self.book.finished().then(|| Text::new("Done").bold());
        hstack![8;
            Text::new(self.book.title.as_str()),
            Spacer::new(),
            done,
            Button::new("Open", Msg::Open(self.index)),
        ]
    }
}

/// The screen: the one place state lives.
struct Library {
    shelf: Vec<Book>,
    opened: Option<usize>,
}

impl Library {
    fn header(&self) -> impl View<Msg> {
        Text::new(xpui::join!(self.shelf.len(), " books")).bold()
    }
}

impl Screen for Library {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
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

- `body` takes `self` by value. The screen builds a fresh `BookRow` every
  frame, and the row borrows the screen's data instead of copying it.
- A component for any screen carries no message type: it implements
  `View<M>` for every `M` (`impl<M: 'static> View<M> for Setting`). See the
  guide's "A component for any screen".
- A model kept beyond one frame, or shared by screens, is held in an `Rc`.

## Waiting, progress, long lists, first focus

[`waiting-and-lists.md`](waiting-and-lists.md), beside this file, shows each
with an example that compiles:

- a result that arrives later: a state enum, its message returned by `tick`;
- work that blocks: `Popup::new(..).show()`, with `.progress(..)` for a bar;
- progress in a body: `ProgressView`, a ring or a bar;
- a list as long as its data: `LazyVStack` in a `ScrollView`, and
  `.on_appear(message)` on a row near the end to load the next page;
- where focus opens: `.default_focus()` on the screen's next step.

## Small devices

- The body runs on every frame that carries input. Allocate nothing there
  for what has not changed.
- Message values and enum variants cost nothing per use. Every closure type
  is code of its own, so prefer them.
- Components borrow the model; they do not clone it. Pass words as `&str`:
  `Text`, `ListRow`, button and bar titles borrow them for the frame.
- Keep component types few. Each generic component, for each message type,
  is its own copy of code.
- Size is measured, not guessed: build the app and read its size before and
  after.

## Wrong, and right

| Wrong | Right |
|---|---|
| `impl Node` or the `engine` feature in an app | `impl View` with a `body` |
| measuring text to place the next item | a stack; `Spacer` and `.frame` for room |
| `Renderer::draw_text` / `fill_rect` in an app | `Text`, shapes, `.background`; a `Canvas` for art |
| `dessen::dsn_fill` / `dsn_text_box`, or an `impl host::Surface` of the app's own | components; a `Canvas` and its `Pen` for art |
| a backend in a screen: `xpui_dessen::Backend`, `install()`'s token, `xpui_eg::Backend` or its `with_display` | views; on dessen `xpui_dessen::main!` installs and runs, and elsewhere only the firmware's loop holds the backend |
| a `focused: bool` field passed into a body | `.focus_ring()` / `.when_focused(look)` |
| a `selected` or `open` field mutated inside a component | a field of the screen, changed in `update` |
| a network, file or device call in `body` | a service started from `update`; its result a message from `tick` |
| `request_update()` after changing state | a message: `update` changes it, and the runtime repaints |
| `.position(..)` where a stack would do | the stack; `Placement` only for points no layout describes |
| parsing, sorting or filtering inside `body` | a model method called from `update`; the body reads the result |
| `format!` in `body` for a value that changes rarely | a `String` built in `update`, passed as `&str`; `xpui::join!` for short labels |
| `.to_string()` or `.clone()` of the model's words for a view | `Text::new(title.as_str())`: a borrow, no copy |
| one 80-line screen body | named components, each with one job |
| `Box<dyn Fn>` callbacks | a message value or an enum variant |
| text drawn on a `Canvas` | `Text` beside the `Canvas`, in the body |
| measuring a title to pick a smaller font when it is too wide | `Text::new(title).font(Font::title()).shrink_to_fit()`: it steps down to `Font::ui()`, then `Font::ui_small()`, before it is cut |
| a box outlined by hand: a `RoundedRectangle` or `.background(Shape::Rounded(..), Paint::Stroke(..))` round a group or a figure | `GroupBox` or `StatTile`, with `.box_style(BoxStyle::themed().radius(8))` when the theme's corners or stroke will not do |

## Testing

- **The model:** plain unit tests, with no renderer and no xpui.
- **A screen:** drive it as a device would, then read what its components
  report:

```rust
# #[cfg(feature = "inspect")] {
use xpui::prelude::*;
use xpui::screen::{Driver, Runtime};
use xpui::{Key, testing};

#[derive(Clone, Copy)]
enum Msg {
    Open(usize),
}

struct Shelf {
    opened: Option<usize>,
}

impl Screen for Shelf {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        vstack![8;
            Button::new("Emma", Msg::Open(0)),
            Button::new("Dune", Msg::Open(1)),
        ]
    }

    fn update(&mut self, message: Msg) {
        let Msg::Open(index) = message;
        self.opened = Some(index);
    }
}

testing::install();
testing::reset();
let mut runtime = Runtime::new(Shelf { opened: None });
runtime.render();
testing::press(Key::Down);
runtime.run_loop();
testing::press(Key::Confirm);
runtime.run_loop();
assert_eq!(runtime.screen().opened, Some(1));
# }
```

- Tests use the `testing` feature, and `inspect` to read reports.
  `xpui::testing::lower(view)` measures one component on its own.

## Before calling UI work done

Run these first; each has to come back empty or green:

- `cargo clippy --all-targets -- -D warnings`, for every feature set the
  crate has: zero errors and zero warnings, pre-existing ones included. An
  `#[allow]` goes only on the narrowest item, with its reason written beside
  it.
- `grep -rnE 'Rect::new|Point::new|Renderer::|engine' src/` outside
  `Canvas` art: every hit is a question.
- `grep -rn 'use xpui' src/model src/services`: nothing.
- `cargo tree -e normal,features -i xpui | grep -E 'xpui feature "(engine|testing)"'`:
  nothing. `testing` belongs under `[dev-dependencies]`, which a shipped
  build never sees (on a device target the feature stops the build), and
  `engine` in no app.
- `grep -rn 'placement::' src/`: every hit has a reason a reviewer accepts.
- `grep -rnE 'Backend::new|xpui_dessen::install\(\)' src/`: on dessen,
  nothing (`main!` does both); elsewhere, only the firmware's entry point.
- `grep -rnE '\.(fill_rect|draw_line|stroke_rect|draw_text|clear|clip)\(' src/`
  outside a backend crate: every hit is a question, and none is in a screen
  or a component (a `Pen` has none of these; `Vec::clear` is fine).
- `grep -rnE 'Theme::draw_|ScreenChrome::' src/`: nothing; the themed
  furniture is drawn by the components that show it.
- `grep -rnE 'dessen::dsn_|impl .*host::Surface' src/`: nothing in a screen or
  a component. Raw dessen calls and a canvas of the app's own are outside
  XPUI: they bypass layout, focus, reports and the walks.
- Every screen has a walk, a test that drives it (on dessen, a `dsn test`
  scenario with `check` lines), and every model function has a unit test.

Then check by reading:

- [ ] Every new type in a tree is a `View` with a non-empty `body`.
      No `Node` and no `engine`.
- [ ] No body measures, places by coordinates, walks children or calls
      `Renderer`.
- [ ] Every state change goes through a message and `update`; components
      hold no state.
- [ ] No business logic in any `body`. Parsing, rules and formatting are
      model methods with their own unit tests.
- [ ] No I/O in any `body`. Results arrive as messages, and loading and
      failure are states the body renders.
- [ ] No `use xpui` in model or service modules.
- [ ] Each component has one job and a doc comment saying what it shows.
      A body over about 25 lines has been asked whether it does one job.
- [ ] Callbacks are message values or variants unless a capture forces a
      closure.
- [ ] Focus uses `on_tap`, `focus_ring` and `when_focused`, never a flag in a
      body.
- [ ] No text on a `Canvas`.
- [ ] The bar's toolbar is glyphs only, `?` last; text actions are in the
      body.
- [ ] The screen is tested by driving it, and its components report what a
      test reads.
