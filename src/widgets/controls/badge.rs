//! A small plaque whose look says the state of what it labels.

use alloc::string::String;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::View;
use crate::widgets::Text;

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
/// than it is tall, so a single digit sits in a square.
///
/// ```rust
/// # use xpui::{Badge, BadgeState};
/// # xpui::testing::install();
/// # let (count, met) = (3, true);
/// Badge::new(xpui::join!(count)).state(if met { BadgeState::Done } else { BadgeState::Todo });
/// ```
pub struct Badge {
    text: Text,
    state: BadgeState,
    measured: Size,
}

impl Badge {
    /// A badge showing `text`, to do.
    pub fn new(text: impl Into<String>) -> Self {
        Badge {
            text: Text::new(text).bold(),
            state: BadgeState::Todo,
            measured: Size::ZERO,
        }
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

impl<M> View<M> for Badge {
    fn measure(&mut self, available: Size) {
        let room = Size::new((available.width - 2 * PAD).max(0), available.height);
        View::<M>::measure(&mut self.text, room);
        let text = View::<M>::size(&self.text);
        let height = text.height + 2 * PAD;
        self.measured = Size::new((text.width + 2 * PAD).max(height), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let plaque = Rect {
            origin,
            size: self.measured,
        };
        crate::describe!("badge", plaque, self.text.as_str(), "state" => match self.state {
            BadgeState::Todo => "todo",
            BadgeState::Done => "done",
            BadgeState::Wrong => "wrong",
        });
        let shape = Shape::Rounded(self.measured.height / 4);
        match self.state {
            BadgeState::Todo => Renderer::stroke_shape(plaque, shape, 2, Ink::Black),
            BadgeState::Done => Renderer::fill_shape(plaque, shape, Ink::Black),
            // Grey only round the edge: text over a dither breaks up.
            BadgeState::Wrong => {
                Renderer::stroke_shape(plaque, shape, PAD, Ink::Grey);
                Renderer::stroke_shape(plaque, shape, 1, Ink::Black);
            }
        }
        let text = View::<M>::size(&self.text);
        View::<M>::render(
            &self.text,
            origin.offset((self.measured.width - text.width) / 2, PAD),
        );
    }
}
