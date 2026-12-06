//! A number in seven-segment digits, drawn from filled rectangles.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Ink, Renderer};
use crate::layout::UNBOUNDED;
use crate::view::View;

/// Segments lit for 0 to 9: bit 0 the top, then clockwise, bit 6 the middle.
const SEGMENTS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];

/// A number in seven-segment digits: a die's total, a puzzle's cell, a
/// clock. Each digit is twice as tall as it is wide, a quarter of a digit
/// apart.
///
/// Drawn from filled rectangles, so it reads at any size on any panel and
/// needs no font. Without [`digit_width`](SegmentDigits::digit_width) it is
/// as large as fits the space it is offered; on an unbounded one, a line of
/// interface text tall.
///
/// ```rust
/// # use xpui::{Ink, SegmentDigits};
/// # xpui::testing::install();
/// SegmentDigits::new(42);
/// SegmentDigits::new(7).digit_width(24).stroke(5).foreground(Ink::Grey);
/// ```
pub struct SegmentDigits {
    value: u32,
    width: Option<i32>,
    stroke: Option<i32>,
    ink: Ink,
    /// The digit width it was measured at.
    digit: i32,
}

impl SegmentDigits {
    /// `value`, in as many digits as it has.
    pub fn new(value: u32) -> Self {
        SegmentDigits {
            value,
            width: None,
            stroke: None,
            ink: Ink::Black,
            digit: 0,
        }
    }

    /// Each digit `width` pixels wide and twice that tall, whatever it is
    /// offered.
    pub fn digit_width(mut self, width: i32) -> Self {
        self.width = Some(width.max(0));
        self
    }

    /// Strokes `stroke` pixels thick, rather than a fifth of the digit's
    /// width (at least 3).
    pub fn stroke(mut self, stroke: i32) -> Self {
        self.stroke = Some(stroke.max(1));
        self
    }

    /// Draws in `ink`.
    pub fn foreground(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }

    /// How many digits `value` has.
    fn count(&self) -> i32 {
        let (mut count, mut rest) = (1, self.value / 10);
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

    fn fill(&self, rect: Rect) {
        match self.ink {
            Ink::Black => Renderer::fill_rect(rect, true),
            Ink::White => Renderer::fill_rect(rect, false),
            Ink::Grey => Renderer::fill_rect_dither(rect, true),
        }
    }

    /// One digit, `value` from 0 to 9, at `origin`.
    fn digit(&self, origin: Point, value: u32) {
        let (left, top, width) = (origin.x, origin.y, self.digit);
        let thick = self
            .stroke
            .unwrap_or((width / 5).max(3))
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
                self.fill(segment);
            }
        }
    }
}

impl<M> View<M> for SegmentDigits {
    fn measure(&mut self, available: Size) {
        let count = self.count();
        self.digit = self.width.unwrap_or_else(|| {
            let tall = if available.height >= UNBOUNDED {
                i32::MAX
            } else {
                available.height / 2
            };
            // `span(count, w) <= width` for the largest `w`, with the gap a
            // quarter of a digit: w * (5 * count - 1) / 4 <= width.
            let wide = if available.width >= UNBOUNDED {
                i32::MAX
            } else {
                available.width * 4 / (5 * count - 1)
            };
            match tall.min(wide) {
                i32::MAX => Font::ui().line_height() / 2,
                fits => fits.max(0),
            }
        });
        // Never wider than it was told to be, now that the gaps are rounded.
        while self.digit > 0
            && available.width < UNBOUNDED
            && Self::span(count, self.digit) > available.width
            && self.width.is_none()
        {
            self.digit -= 1;
        }
    }

    fn size(&self) -> Size {
        if self.digit <= 0 {
            return Size::ZERO;
        }
        Size::new(Self::span(self.count(), self.digit), 2 * self.digit)
    }

    fn render(&self, origin: Point) {
        if self.digit <= 0 {
            return;
        }
        crate::describe!("text", Rect { origin, size: View::<()>::size(self) },
            crate::host::inspect::Num::new(self.value as i32).as_str(), "font" => "digits");
        let mut digits = [0u32; 10];
        let (mut count, mut rest) = (0, self.value);
        loop {
            digits[count] = rest % 10;
            count += 1;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        let mut x = origin.x;
        // Stored least significant first, so they are painted in reverse.
        for &value in digits[..count].iter().rev() {
            self.digit(Point::new(x, origin.y), value);
            x += self.digit + self.digit / 4;
        }
    }
}

#[cfg(test)]
mod tests;
