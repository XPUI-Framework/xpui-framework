//! A small plaque whose look says the state of what it labels.

use alloc::string::String;

use core::marker::PhantomData;

use crate::geometry::{Insets, Rect};
use crate::host::{Font, Ink, Shape};
use crate::layout::{Modifiers, Report};
use crate::view::{Element, View};
use crate::widgets::Text;
use crate::widgets::{Canvas, Pen};

/// What a [`Badge`] says about the thing it labels.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum BadgeState {
    /// Still to do: an outlined plaque.
    #[default]
    Todo,
    /// Done: a solid plaque with light text.
    Done,
    /// Wrong, or over: an outlined plaque with a wide grey border, its text
    /// on paper so it stays legible on a 1-bit panel.
    Wrong,
}

/// Room around the text, each side.
const PAD: i32 = 4;

/// A short label on a rounded plaque, its state shown by the plaque itself
/// rather than described in a sentence: a row's clue, a count, a tag.
///
/// The corner radius is a quarter of its height, and it is never narrower
/// than it is tall, so a single digit sits in a square. A to-do or wrong
/// badge paints paper inside its outline: it is opaque, never see-through,
/// over whatever lies under it.
///
/// ```rust
/// # use xpui::{Badge, BadgeState};
/// # xpui::testing::install();
/// # let (count, met) = (3, true);
/// Badge::<()>::new(xpui::join!(count)).state(if met { BadgeState::Done } else { BadgeState::Todo });
/// ```
pub struct Badge<M> {
    text: Text,
    font: Font,
    state: BadgeState,
    message: PhantomData<fn() -> M>,
}

impl<M> Badge<M> {
    /// A badge showing `text`, to do.
    pub fn new(text: impl Into<String>) -> Self {
        Badge {
            text: Text::new(text).bold(),
            font: Font::ui().bold(),
            state: BadgeState::Todo,
            message: PhantomData,
        }
    }

    /// Sets its text in `font`, bold: the small face (`Font::ui_small()`)
    /// for clues beside cells too small for a badge in the body's.
    pub fn font(mut self, font: Font) -> Self {
        self.text = self.text.font(font.bold());
        self.font = font.bold();
        self
    }

    /// Shows `state`.
    pub fn state(mut self, state: BadgeState) -> Self {
        self.state = state;
        let ink = if state == BadgeState::Done {
            Ink::White
        } else {
            Ink::Black
        };
        self.text = self.text.foreground(ink);
        self
    }
}

impl<M: 'static> View for Badge<M> {
    type Message = M;

    /// The text with `PAD` round it, at least as wide as it is tall, on a
    /// plaque of rounded fills whose corners are a quarter of its height.
    fn body(self) -> impl Element<M> {
        let height = self.font.line_height() + 2 * PAD;
        let state = self.state;
        let report = Report::new("badge", self.text.as_str()).state(
            "state",
            match state {
                BadgeState::Todo => "todo",
                BadgeState::Done => "done",
                BadgeState::Wrong => "wrong",
            },
        );
        self.text
            .padding(PAD)
            .frame_min(height, 0)
            .background_view(Canvas::new(move |pen: &Pen, plaque: Rect| {
                plaque_of(pen, plaque, state)
            }))
            .report(report)
    }
}

/// The badge's plaque in `state`, filling `plaque`: filled, inside out,
/// never stroked. The badge owns what is inside its edge, and a fill is one
/// call where a backend without a stroke of its own (dessen) strokes a
/// rounded edge in rows.
fn plaque_of(pen: &Pen, plaque: Rect, state: BadgeState) {
    let radius = plaque.height() / 4;
    let layer = |inset: i32, ink: Ink| {
        let shape = Shape::Rounded((radius - inset).max(0));
        pen.fill(plaque.inset(Insets::all(inset)), shape, ink);
    };
    layer(0, Ink::Black);
    match state {
        BadgeState::Todo => layer(2, Ink::White),
        BadgeState::Done => {}
        // Grey only round the edge, inside a 1 px ink line: text over a
        // dither breaks up.
        BadgeState::Wrong => {
            layer(1, Ink::Grey);
            layer(PAD, Ink::White);
        }
    }
}
