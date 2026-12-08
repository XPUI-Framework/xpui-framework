//! A rule between sections.

use core::marker::PhantomData;

use crate::host::Ink;
use crate::layout::{Modifiers, Report};
use crate::view::{Element, View};
use crate::widgets::Rectangle;

/// A line spanning the width it is given, for separating sections.
///
/// One pixel of ink unless told otherwise: [`thickness`](Divider::thickness),
/// [`ink`](Divider::ink) (`Ink::Grey` for a dithered rule), and
/// [`vertical`](Divider::vertical) for a rule between columns. It keeps to
/// the frame it is given; a screen's rule under its bar is the screen's.
///
/// ```rust
/// # use xpui::{Divider, Ink, Text, VStack, vstack};
/// # xpui::testing::install();
/// # let _: VStack<()> =
/// vstack![8;
///     Text::new("Wi-Fi"),
///     Divider::new(),
///     Text::new("Bluetooth"),
///     Divider::new().thickness(2).ink(Ink::Grey),
/// ]
/// # ;
/// ```
pub struct Divider<M> {
    vertical: bool,
    thickness: i32,
    ink: Ink,
    message: PhantomData<fn() -> M>,
}

impl<M> Default for Divider<M> {
    fn default() -> Self {
        Divider::new()
    }
}

impl<M> Divider<M> {
    /// A rule across the width it is given.
    pub fn new() -> Self {
        Divider {
            vertical: false,
            thickness: 1,
            ink: Ink::Black,
            message: PhantomData,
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
}

impl<M> View for Divider<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        // The rule takes the length it is offered and its thickness across.
        let (width, height) = match self.vertical {
            true => (self.thickness, 0),
            false => (0, self.thickness),
        };
        let vertical = if self.vertical { "yes" } else { "no" };
        let report = Report::new("rule", "")
            .state("vertical", vertical)
            .state("full", "no")
            .whole();
        Rectangle::new()
            .fill(self.ink)
            .frame(width, height)
            .report(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Point, Size};
    use crate::testing;
    use crate::view::Node;

    fn drawn(divider: Divider<()>, available: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        let mut divider = testing::lower(divider);
        divider.measure(available);
        divider.render(Point::new(20, 30));
        testing::ops_log().iter().map(|op| op.to_line()).collect()
    }

    #[test]
    fn a_divider_with_no_length_draws_nothing() {
        let unbounded = crate::layout::UNBOUNDED;
        assert!(drawn(Divider::new().vertical(), Size::new(100, unbounded)).is_empty());
        assert!(drawn(Divider::new(), Size::new(0, 50)).is_empty());
    }

    /// One pixel of ink, the length offered: the pixels a one-pixel line
    /// across always drew.
    #[test]
    fn the_default_is_one_pixel_of_ink_across() {
        assert_eq!(
            drawn(Divider::new(), Size::new(100, 50)),
            ["shape       (20,30 100x1) rect fill"]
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
}
