# Waiting, progress, long lists and first focus

The second half of the `xpui-components` skill: read [`SKILL.md`](SKILL.md)
first. Every example here compiles as a doctest of `xpui`.

## Waiting for a result

```rust
use xpui::prelude::*;

/// I/O behind a small module: no xpui here. `poll` answers once the reply
/// has arrived; the request was started from `update`.
mod catalog {
    pub fn poll() -> Option<Result<Vec<String>, String>> {
        Some(Ok(vec!["Emma".into(), "Dune".into()]))
    }
}

/// What the screen knows about the catalog: the body renders each case.
enum Catalog {
    Loading,
    Loaded(Vec<String>),
    Failed(String),
}

#[derive(Clone)]
enum Msg {
    Arrived(Result<Vec<String>, String>),
}

struct Browse {
    catalog: Catalog,
}

impl Screen for Browse {
    type Message = Msg;

    fn tick(&self) -> Option<Msg> {
        match self.catalog {
            Catalog::Loading => catalog::poll().map(Msg::Arrived),
            _ => None,
        }
    }

    fn body(&self) -> impl View<Msg> {
        match &self.catalog {
            Catalog::Loading => Text::new("Loading").boxed(),
            Catalog::Failed(reason) => Text::new(reason.as_str()).boxed(),
            Catalog::Loaded(titles) => {
                ForEach::new(titles.iter(), |title| Text::new(title.as_str())).boxed()
            }
        }
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Arrived(Ok(titles)) => self.catalog = Catalog::Loaded(titles),
            Msg::Arrived(Err(reason)) => self.catalog = Catalog::Failed(reason),
        }
    }
}
```

`tick` returns `Some` once per arrival and `None` on every other frame:
`update` moves the state on, so the next `tick` has nothing to report. A
message on every frame would repaint the panel on every frame.

A frame runs when the backend runs one. A firmware's loop runs one each turn.
dessen has no timer event, so a dessen app runs one per event (a key, a tap)
and one straight after each frame that repainted: to show "Connecting" before
a call that blocks, set it in `update` and return the call's message from
`tick`. A reply that arrives on its own is still noticed at the next input.

## Work that blocks, one step a frame

Work made of calls that each block (join the network, ask, download) is
best as the screen's state, SwiftUI's `.task` writing an `@State` the body
reads. `update` moves to the next step and returns; the screen paints its
words; on the next frame `tick` hands that step's message to `update`, which
makes the one call that blocks. So the words are on the panel before each
call starts, and nothing draws outside the body. On dessen a frame runs
straight after each one that painted, so the steps follow one another.

```rust
use xpui::prelude::*;
use xpui::App;

/// Calls that block, behind a service: no xpui here.
mod service {
    pub fn join_network() {}
    pub fn download() {}
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Joining,
    Downloading,
    Done,
}

#[derive(Clone)]
enum Msg {
    Run,
}

struct Import {
    step: Step,
}

impl Screen for Import {
    type Message = Msg;

    // The step the body names runs on the frame after it is shown.
    fn tick(&self) -> Option<Msg> {
        (self.step != Step::Done).then_some(Msg::Run)
    }

    fn body(&self) -> impl View<Msg> {
        Text::new(match self.step {
            Step::Joining => "Joining Wi-Fi",
            Step::Downloading => "Downloading",
            Step::Done => "Imported",
        })
    }

    fn update(&mut self, Msg::Run: Msg) {
        self.step = match self.step {
            Step::Joining => {
                service::join_network();
                Step::Downloading
            }
            Step::Downloading => {
                service::download();
                Step::Done
            }
            Step::Done => Step::Done,
        };
    }
}

# xpui::testing::install();
let mut app = App::new(Import { step: Step::Joining });
let mut shown = Vec::new();
for _ in 0..3 {
    xpui::testing::reset();
    app.render();
    shown.push(xpui::testing::drawn_text().pop().map(|text| text.2));
    app.tick();
}
assert_eq!(shown, [Some("Joining Wi-Fi".into()), Some("Downloading".into()), Some("Imported".into())]);
```

## Work that blocks: a popup

On dessen a call that blocks parks the app, so nothing repaints until it
returns. Put a `Popup` on the panel first, from `update`: `show` draws it at
once, and the screen painted after `update` returns clears it. With a bar,
each `progress` redraws the popup alone and hands it to the panel.

```rust
# use xpui::Popup;
# xpui::testing::install();
# fn download(report: &mut dyn FnMut(u32)) { report(50); report(100); }
let mut shown = Popup::new("Downloading").progress(0).show();
download(&mut |percent| shown.progress(percent));
shown.hide();
```

One blocking call that reports how it is going in words, through a
callback, says each with `shown.message(..)`, which puts the popup up again
where it is. A popup the screen's state puts up, such as one with a Cancel
button for work driven by `tick`, is `NavigationScreen::popup(Some(..))` in
the body.

## Progress in a body

`ProgressView` is SwiftUI's: `ProgressView::new()` is a ring for work of no
known length, and `percent` or `value(current, total)` a bar, labelled with
its percentage unless `label` says otherwise. There is no other bar type:
a bar that should not look like the theme's takes a `ProgressBarStyle` with
`bar_style`, never a bar drawn in a `Canvas`.

```rust
# use xpui::prelude::*;
# use xpui::{ProgressBarStyle, ProgressView};
# xpui::testing::install();
let _: VStack<()> = vstack![8;
    ProgressView::new(),
    ProgressView::percent(40).label("2 of 5"),
    ProgressView::value(3, 12).label("").height(2),
    ProgressView::percent(37).bar_style(ProgressBarStyle::filled().shape(Shape::Capsule)),
];
```

## A list as long as its data

A `LazyVStack` in a `ScrollView` builds only the rows in sight, one at a
time, so a catalog of any length costs one row of memory. A row is its
index. To load the next page, mark a row a few before the last with
`.on_appear(message)`: it sends once when the row comes into sight, and
`update` starts the request, whose result comes back from `tick` as above.

```rust
# use xpui::prelude::*;
# use xpui::{CONTROL_SPACING, LazyVStack, ScrollView};
# #[derive(Clone)]
# enum Msg { Open(usize), More }
# xpui::testing::install();
let titles = ["Dune", "Emma", "Hyperion", "Ivanhoe", "Kim"];
let rows = LazyVStack::new(
    CONTROL_SPACING,
    ForEach::new(0..titles.len(), |row| {
        let book = Text::new(titles[row]).on_tap(Msg::Open(row)).focus_ring();
        match row + 3 == titles.len() {
            true => Either::First(book.on_appear(Msg::More)),
            false => Either::Second(book),
        }
    }),
);
let _: ScrollView<Msg> = ScrollView::new(rows);
```

Rows in the theme's list look, with its highlight and row heights, work the
same way through a `List`: `List::from(ForEach::new(0..count, |row|
list_row(row)))`, each a `ListRow`, in a `ScrollView`.

## Where focus opens

Focus starts on a screen's first control. `.default_focus()` starts it on
the one the reader most likely wants, SwiftUI's `prefersDefaultFocus`; once
focus moves, the screen keeps it where it went.

```rust
# use xpui::prelude::*;
# use xpui::ButtonStyle;
# #[derive(Clone)]
# enum Msg { Info, Download }
# xpui::testing::install();
let _: HStack<Msg> = hstack![8;
    Button::new("More Info", Msg::Info),
    Button::new("Download", Msg::Download).style(ButtonStyle::Prominent).default_focus(),
];
```
