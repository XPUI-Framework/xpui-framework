//! A small plaque whose look says the state of what it labels.

use alloc::borrow::Cow;

use crate::geometry::{Insets, Rect};
use crate::host::{Font, Ink, Shape};
use crate::layout::{Description, Modifiers};
use crate::view::View;
use crate::widgets::Text;
use crate::widgets::{Canvas, Pen};

/// What a [`Badge`] says about the thing it labels.
///
/// ```rust
/// # use xpui::{Badge, BadgeState};
/// # xpui::testing::install();
/// let _ = Badge::new("3").state(BadgeState::Done);
/// assert_eq!(BadgeState::default(), BadgeState::Todo);
/// ```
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

/// Room above and below the text.
const PAD: i32 = 4;

/// Room across the text, each side: the widest edge, a wrong badge's `PAD`,
/// and 2 px of paper inside it.
const SIDE: i32 = PAD + 2;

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
/// Badge::new(xpui::join!(count)).state(if met { BadgeState::Done } else { BadgeState::Todo });
/// ```
pub struct Badge<'a> {
    text: Text<'a>,
    font: Font,
    state: BadgeState,
}

impl<'a> Badge<'a> {
    /// A badge showing `text`, to do.
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Badge {
            text: Text::new(text).bold(),
            font: Font::ui().bold(),
            state: BadgeState::Todo,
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

impl<M: 'static> View<M> for Badge<'_> {
    /// The text with `PAD` above and below it and `SIDE` to each side, at
    /// least as wide as it is tall, on a plaque of rounded fills whose
    /// corners are a quarter of its height. Across, a glyph's ink reaches the
    /// end of its advance, so paper is kept there in every state; above and
    /// below, the line's own leading keeps it.
    fn body(self) -> impl View<M> {
        let height = self.font.line_height() + 2 * PAD;
        let state = self.state;
        let report = Description::new("badge", self.text.as_str()).state(
            "state",
            match state {
                BadgeState::Todo => "todo",
                BadgeState::Done => "done",
                BadgeState::Wrong => "wrong",
            },
        );
        // At least as wide as it is tall: the width the text paints at is a
        // font metric, so what a short text lacks is padding, split as
        // centring splits it, the odd pixel on the right.
        let text_width = self.font.text_width(self.text.as_str());
        let slack = (height - text_width - 2 * SIDE).max(0);
        let insets = Insets {
            top: PAD,
            right: SIDE + slack - slack / 2,
            bottom: PAD,
            left: SIDE + slack / 2,
        };
        self.text
            .padding(insets)
            .background_view(Canvas::new(move |pen: &Pen, plaque: Rect| {
                plaque_of(pen, plaque, state)
            }))
            .describe(report)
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
    // The edge's width, the white or grey inset inside the ink: a `.border`
    // round it sets that width.
    let edge = crate::layout::claim_outline;
    match state {
        BadgeState::Todo => {
            layer(0, Ink::Black);
            layer(edge(2), Ink::White);
        }
        BadgeState::Done => layer(0, Ink::Black),
        // Grey only round the edge, inside a 1 px ink line: text over a
        // dither breaks up.
        BadgeState::Wrong => {
            layer(0, Ink::Black);
            layer(edge(1), Ink::Grey);
            layer(PAD, Ink::White);
        }
    }
}
