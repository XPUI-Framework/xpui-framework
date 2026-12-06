//! A rule between sections.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::UNBOUNDED;
use crate::view::View;

/// A line spanning the width it is given, for separating sections.
///
/// One pixel of ink unless told otherwise: [`thickness`](Divider::thickness),
/// [`ink`](Divider::ink) (`Ink::Grey` for a dithered rule),
/// [`vertical`](Divider::vertical) for a rule between columns, and
/// [`full_bleed`](Divider::full_bleed) for one that runs edge to edge of the
/// panel, past the content's side margins.
///
/// ```rust
/// # use xpui::{Divider, Ink, Text, VStack, vstack};
/// # xpui::testing::install();
/// # let _: VStack<()> =
/// vstack![8;
///     Text::new("Wi-Fi"),
///     Divider::new(),
///     Text::new("Bluetooth"),
///     Divider::new().thickness(2).ink(Ink::Grey).full_bleed(),
/// ]
/// # ;
/// ```
pub struct Divider {
    vertical: bool,
    thickness: i32,
    ink: Ink,
    full_bleed: bool,
    measured: Size,
}

impl Default for Divider {
    fn default() -> Self {
        Divider::new()
    }
}

impl Divider {
    /// A rule across the width it is given.
    pub fn new() -> Self {
        Divider {
            vertical: false,
            thickness: 1,
            ink: Ink::Black,
            full_bleed: false,
            measured: Size::ZERO,
        }
    }

    /// A rule down the height it is given, rather than across.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The rule's width in pixels; 1 unless this is called.
    pub fn thickness(mut self, pixels: i32) -> Self {
        self.thickness = pixels.max(1);
        self
    }

    /// The rule's ink; `Ink::Grey` is a dithered rule.
    pub fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }

    /// Runs the rule across the whole panel, past the margins its parent
    /// keeps; a vertical rule is unaffected.
    pub fn full_bleed(mut self) -> Self {
        self.full_bleed = true;
        self
    }
}

impl<M> View<M> for Divider {
    fn measure(&mut self, available: Size) {
        let take = |extent: i32| {
            if extent >= UNBOUNDED {
                0
            } else {
                extent.max(0)
            }
        };
        self.measured = if self.vertical {
            Size::new(self.thickness, take(available.height))
        } else {
            Size::new(take(available.width), self.thickness)
        };
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let (width, height) = (self.measured.width, self.measured.height);
        if width <= 0 || height <= 0 {
            return;
        }
        crate::describe!("rule", Rect { origin, size: self.measured }, "",
            "vertical" => crate::host::inspect::yes(self.vertical), "full" => crate::host::inspect::yes(self.full_bleed));
        if self.full_bleed && !self.vertical {
            let panel = Renderer::screen_size().width;
            let rule = Rect::new(0, origin.y, panel, height);
            return Renderer::fill_shape(rule, Shape::Rect, self.ink);
        }
        if self.thickness == 1 && self.ink == Ink::Black {
            // One pixel of ink is a line, as it always was.
            let end = if self.vertical {
                origin.offset(0, height - 1)
            } else {
                origin.offset(width - 1, 0)
            };
            return Renderer::draw_line(origin, end);
        }
        Renderer::fill_shape(
            Rect::new(origin.x, origin.y, width, height),
            Shape::Rect,
            self.ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    fn drawn(divider: Divider, available: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        let mut divider = divider;
        View::<()>::measure(&mut divider, available);
        View::<()>::render(&divider, Point::new(20, 30));
        testing::ops_log().iter().map(|op| op.to_line()).collect()
    }

    #[test]
    fn a_divider_with_no_length_draws_nothing() {
        let unbounded = crate::layout::UNBOUNDED;
        assert!(drawn(Divider::new().vertical(), Size::new(100, unbounded)).is_empty());
        assert!(drawn(Divider::new(), Size::new(0, 50)).is_empty());
    }

    #[test]
    fn the_default_is_one_pixel_line_across() {
        assert_eq!(
            drawn(Divider::new(), Size::new(100, 50)),
            ["line        (20,30) -> (119,30)"]
        );
    }

    #[test]
    fn thick_grey_and_vertical_rules_are_filled() {
        assert_eq!(
            drawn(
                Divider::new().thickness(3).ink(Ink::Grey),
                Size::new(100, 50)
            ),
            ["shape       (20,30 100x3) rect fill grey"]
        );
        assert_eq!(
            drawn(Divider::new().vertical().thickness(2), Size::new(100, 50)),
            ["shape       (20,30 2x50) rect fill"]
        );
    }

    #[test]
    fn a_full_bleed_rule_spans_the_panel() {
        let width = testing::SCREEN_WIDTH;
        assert_eq!(
            drawn(Divider::new().full_bleed(), Size::new(100, 50)),
            [alloc::format!("shape       (0,30 {width}x1) rect fill")]
        );
    }
}
