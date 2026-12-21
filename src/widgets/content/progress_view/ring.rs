//! The ring of a [`Circular`](crate::Circular) progress view: eight dots,
//! three of them inked, turned a step at a time.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape, Theme, ThemeMetric};
use crate::view::{Node, View};

/// Where each of the ring's eight dots sits, in thousandths of its radius,
/// clockwise from the top.
const DOTS: [(i32, i32); 8] = [
    (0, -1000),
    (707, -707),
    (1000, 0),
    (707, 707),
    (0, 1000),
    (-707, 707),
    (-1000, 0),
    (-707, -707),
];

/// How many of the ring's dots, the last before the top one, are filled;
/// the rest are outlined. Grey would be a dither on e-paper, too faint at
/// this size.
const INKED: usize = 3;

/// The ring of a [`Circular`](crate::Circular) progress view, as tall and as wide as a line
/// of body text.
#[derive(Default)]
pub(crate) struct Ring {
    /// How many dots the inked ones have moved on, clockwise.
    pub(crate) step: u32,
    pub(super) measured: Size,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Ring {}
impl<M> Node<M> for Ring {
    fn measure(&mut self, _available: Size) {
        let side = Ring::side();
        self.measured = Size::new(side, side);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        Ring::draw(
            Rect {
                origin,
                size: self.measured,
            },
            self.step,
        );
    }
}

impl Ring {
    /// A ring's side: a line of body text.
    pub(crate) fn side() -> i32 {
        Theme::metric(ThemeMetric::HeaderHeight) - 16
    }

    /// Draws a ring in the square `bounds`, its inked dots `step` on.
    pub(crate) fn draw(bounds: Rect, step: u32) {
        let side = bounds.width();
        let dot = (side / 4).max(3);
        let reach = (side - dot) / 2;
        for (index, (across, down)) in DOTS.iter().enumerate() {
            let x = bounds.x() + reach + across * reach / 1000;
            let y = bounds.y() + reach + down * reach / 1000;
            let rect = Rect::new(x, y, dot, dot);
            let turned = (index + DOTS.len() - step as usize % DOTS.len()) % DOTS.len();
            match turned >= DOTS.len() - INKED {
                true => Renderer::fill_shape(rect, Shape::Circle, Ink::Black),
                false => Renderer::stroke_shape(rect, Shape::Circle, 1, Ink::Black),
            }
        }
    }
}

impl<M> View<M> for Ring {
    crate::view::primitive!(M);
}
