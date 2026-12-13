//! A number in seven-segment digits, drawn from filled rectangles.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Ink, Renderer, Shape};
use crate::layout::{Description, INFINITY, Modifiers};
use crate::view::View;
use crate::widgets::{Canvas, Pen};

/// Segments lit for 0 to 9: bit 0 the top, then clockwise, bit 6 the middle.
const SEGMENTS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];

/// A number in seven-segment digits: a die's total, a puzzle's cell, a
/// clock. Each digit is twice as tall as it is wide, a quarter of a digit
/// apart.
///
/// Drawn from filled rectangles, so it reads at any size on any panel and
/// needs no font. Without [`digit_width`](SegmentDigits::digit_width) it is
/// as large as fits the space it is offered, sized for its own digits or
/// [`min_digits`](SegmentDigits::min_digits), whichever are more; on an
/// unbounded space, a line of interface text tall.
///
/// ```rust
/// # use xpui::{Ink, SegmentDigits, VStack, vstack};
/// # xpui::testing::install();
/// let _: VStack<()> = vstack![8;
///     SegmentDigits::new(42),
///     SegmentDigits::new(7).digit_width(24).thickness(5).foreground(Ink::Grey),
///     SegmentDigits::new(7).min_digits(3),
/// ];
/// ```
pub struct SegmentDigits {
    value: u32,
    width: Option<i32>,
    /// How many digits the size is worked out for, at least.
    min_digits: i32,
    /// The strokes' thickness in pixels, or `None` for a fifth of the
    /// digit's width, at least 3 pixels and at most a third.
    thickness: Option<i32>,
    ink: Ink,
}

impl SegmentDigits {
    /// `value`, in as many digits as it has.
    pub fn new(value: u32) -> Self {
        SegmentDigits {
            value,
            width: None,
            min_digits: 1,
            thickness: None,
            ink: Ink::Black,
        }
    }

    /// Each digit `width` pixels wide and twice that tall, whatever it is
    /// offered.
    pub fn digit_width(mut self, width: i32) -> Self {
        self.width = Some(width.max(0));
        self
    }

    /// Sized as if it had at least `count` digits, so the number keeps its
    /// size as it changes: a die's roll from 7 to 100, a score past 9. It
    /// is as wide as its own digits still. A
    /// [`digit_width`](SegmentDigits::digit_width) fixes the size, and this
    /// then changes nothing.
    pub fn min_digits(mut self, count: u8) -> Self {
        self.min_digits = i32::from(count);
        self
    }

    /// Draws its segments `thickness` pixels thick, rather than a fifth of
    /// the digit's width (at least 3, but at most a third, so a small
    /// digit's openings stay open).
    pub fn thickness(mut self, thickness: i32) -> Self {
        self.thickness = Some(thickness.max(1));
        self
    }

    /// Draws in `ink`.
    pub fn foreground(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }
}

/// How many digits `value` has.
fn count(value: u32) -> i32 {
    let (mut count, mut rest) = (1, value / 10);
    while rest > 0 {
        count += 1;
        rest /= 10;
    }
    count
}

/// The width of `count` digits `digit` wide, with their gaps.
fn span(count: i32, digit: i32) -> i32 {
    count * digit + (count - 1) * (digit / 4)
}

/// How the digits are drawn: their thickness, as [`SegmentDigits`] keeps
/// it, and their ink.
#[derive(Clone, Copy)]
struct Look {
    thickness: Option<i32>,
    ink: Ink,
}

impl Look {
    /// Through the host's rectangle fill rather than the pen's shapes: the
    /// same pixels, inside the canvas's clip, for less code.
    fn fill(&self, _pen: &Pen, rect: Rect) {
        match self.ink {
            Ink::Black => Renderer::fill_rect(rect, true),
            Ink::White => Renderer::fill_rect(rect, false),
            Ink::Grey => Renderer::fill_rect_dither(rect, true),
            Ink::LightGrey => Renderer::fill_shape(rect, Shape::Rect, Ink::LightGrey),
        }
    }

    /// One digit `width` wide, `value` from 0 to 9, at `origin`.
    fn digit(&self, pen: &Pen, origin: Point, width: i32, value: u32) {
        let (left, top) = (origin.x, origin.y);
        // Two strokes and the opening between them: never thicker than the
        // opening, so an 8 stays an 8 below 9 px.
        let thick = match self.thickness {
            Some(thickness) => thickness,
            None => (width / 5).max(3).min(width / 3),
        }
        .min(width / 2)
        .max(1);
        let lit = SEGMENTS[(value % 10) as usize];
        let segments = [
            Rect::new(left, top, width, thick),
            Rect::new(left + width - thick, top, thick, width),
            Rect::new(left + width - thick, top + width, thick, width),
            Rect::new(left, top + 2 * width - thick, width, thick),
            Rect::new(left, top + width, thick, width),
            Rect::new(left, top, thick, width),
            Rect::new(left, top + width - thick / 2, width, thick),
        ];
        for (bit, segment) in segments.into_iter().enumerate() {
            if lit & (1 << bit) != 0 {
                self.fill(pen, segment);
            }
        }
    }
}

impl<M> View<M> for SegmentDigits {
    /// The digits on a canvas sized to them: as large as fits what it is
    /// offered, or as [`digit_width`](SegmentDigits::digit_width) says.
    fn body(self) -> impl View<M> {
        let value = self.value;
        // The number is written out only for a report there is to read.
        #[cfg(feature = "inspect")]
        let number = crate::host::inspect::Num::new(value as i32);
        #[cfg(feature = "inspect")]
        let label = number.as_str();
        #[cfg(not(feature = "inspect"))]
        let label = "";
        let report = Description::new("text", label).state("font", "digits");
        let look = Look {
            thickness: self.thickness,
            ink: self.ink,
        };
        let (fixed, least) = (self.width, count(value).max(self.min_digits));
        Canvas::new(move |pen: &Pen, bounds: Rect| {
            let digit = bounds.height() / 2;
            if digit <= 0 {
                return;
            }
            let mut digits = [0u32; 10];
            let (mut count, mut rest) = (0, value);
            loop {
                digits[count] = rest % 10;
                count += 1;
                rest /= 10;
                if rest == 0 {
                    break;
                }
            }
            let mut x = bounds.x();
            // Stored least significant first, so they are painted in reverse.
            for &figure in digits[..count].iter().rev() {
                look.digit(pen, Point::new(x, bounds.y()), digit, figure);
                x += digit + digit / 4;
            }
        })
        .sized(
            move |available| match digit_width(fixed, least, available) {
                digit if digit <= 0 => Size::ZERO,
                digit => Size::new(span(count(value), digit), 2 * digit),
            },
        )
        .describe(report)
    }
}

/// The digit width: `fixed` when set, else the largest whose `least` digits
/// fit `available`; on an unbounded space, half a line of interface text.
fn digit_width(fixed: Option<i32>, least: i32, available: Size) -> i32 {
    let mut digit = fixed.unwrap_or_else(|| {
        let tall = if available.height >= INFINITY {
            i32::MAX
        } else {
            available.height / 2
        };
        // `span(least, w) <= width` for the largest `w`, with the gap a
        // quarter of a digit: w * (5 * least - 1) / 4 <= width.
        let wide = if available.width >= INFINITY {
            i32::MAX
        } else {
            available.width * 4 / (5 * least - 1)
        };
        match tall.min(wide) {
            i32::MAX => Font::ui().line_height() / 2,
            fits => fits.max(0),
        }
    });
    // Never wider than it was told to be, now that the gaps are rounded.
    while digit > 0
        && available.width < INFINITY
        && span(least, digit) > available.width
        && fixed.is_none()
    {
        digit -= 1;
    }
    digit
}

#[cfg(test)]
mod tests;
