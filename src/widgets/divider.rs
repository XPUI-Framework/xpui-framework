//! A rule between sections.

use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::layout::fixed_axes;
use crate::view::{Node, Stacking, View};
use crate::widgets::Rectangle;

/// A line for separating sections, as SwiftUI's: across in a
/// [`VStack`](crate::VStack) or outside any stack, down in an
/// [`HStack`](crate::HStack), spanning the length it is offered.
///
/// One pixel thick unless a frame round it fixes the size across the rule,
/// as SwiftUI's `Divider().frame(height: 2)` does: its height for a rule
/// across, its width for a rule down. The nearest frame decides, up to the
/// stack the divider is in; one with only a least or a most size fixes
/// nothing. [`ink`](Divider::ink) `Ink::Grey` is a dithered rule.
///
/// ```rust
/// # use xpui::{Divider, Ink, Modifiers, NATURAL, Text, VStack, hstack, vstack};
/// # xpui::testing::install();
/// # let _: VStack<()> =
/// vstack![8;
///     Text::new("Wi-Fi"),
///     Divider::new(),
///     Text::new("Bluetooth"),
///     Divider::new().ink(Ink::Grey).frame(NATURAL.height(2)),
///     hstack![8; Text::new("Left"), Divider::new(), Text::new("Right")],
/// ]
/// # ;
/// ```
pub struct Divider {
    /// The rule itself: a filled rectangle, measured to the rule's size.
    rule: Rectangle,
    /// Down, as the stack round it ran when it was measured.
    down: bool,
}

impl Default for Divider {
    fn default() -> Self {
        Divider::new()
    }
}

impl Divider {
    /// A one-pixel rule, across or down as the stack round it runs.
    pub fn new() -> Self {
        Divider {
            rule: Rectangle::new(),
            down: false,
        }
    }

    /// The rule's ink; `Ink::Grey` is a dithered rule.
    pub fn ink(mut self, ink: Ink) -> Self {
        self.rule = self.rule.fill(ink);
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Divider {}
impl<M> Node<M> for Divider {
    fn measure(&mut self, available: Size) {
        let down = crate::layout::stack_runs_across();
        // The length offered along the rule; across it, the nearest frame's
        // fixed size, or one pixel where it fixes none. The rectangle takes
        // what it is offered.
        let fixed = fixed_axes::get();
        let across = |axis: u8, offered: i32| if fixed & axis != 0 { offered } else { 1 };
        let offer = match down {
            true => Size::new(across(fixed_axes::WIDTH, available.width), available.height),
            false => Size::new(
                available.width,
                across(fixed_axes::HEIGHT, available.height),
            ),
        };
        self.down = down;
        Node::<M>::measure(&mut self.rule, offer);
    }

    fn size(&self) -> Size {
        Node::<M>::size(&self.rule)
    }

    fn render(&self, origin: Point) {
        // Reported as the rule alone, not as the rectangle it draws.
        #[cfg(feature = "inspect")]
        {
            let size = Node::<M>::size(self);
            let vertical = if self.down { "yes" } else { "no" };
            let bounds = crate::geometry::Rect { origin, size };
            crate::describe!("rule", bounds, "", "vertical" => vertical, "full" => "no");
            crate::host::inspect::silently(|| Node::<M>::render(&self.rule, origin));
        }
        #[cfg(not(feature = "inspect"))]
        Node::<M>::render(&self.rule, origin);
    }

    fn stacking(&self) -> Stacking {
        Stacking::FIXED
    }
}

impl<M> View<M> for Divider {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Description, Modifiers, NATURAL};
    use crate::testing;
    use crate::{Text, hstack, vstack};

    fn drawn(view: impl View<()>, available: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        let mut node = testing::lower::<()>(view);
        node.measure(available);
        node.render(Point::new(20, 30));
        testing::ops_log()
            .iter()
            .map(|op| op.to_line())
            .filter(|line| line.starts_with("shape"))
            .collect()
    }

    #[test]
    fn across_outside_a_stack_and_in_a_vstack_down_in_an_hstack() {
        let offer = Size::new(100, 50);
        assert_eq!(
            drawn(Divider::new(), offer),
            ["shape       (20,30 100x1) rect fill"]
        );
        let column = vstack![0; Divider::new()];
        assert_eq!(
            drawn(column, offer),
            ["shape       (20,30 100x1) rect fill"]
        );
        let row = hstack![0; Divider::new()];
        assert_eq!(drawn(row, offer), ["shape       (20,30 1x50) rect fill"]);
    }

    /// A vstack in an hstack: the nearest stack says, and the outer one's
    /// way comes back after it.
    #[test]
    fn the_nearest_stack_decides() {
        let row = hstack![0; vstack![0; Divider::new()], Divider::new()];
        let rules = drawn(row, Size::new(100, 50));
        assert_eq!(rules.len(), 2);
        assert!(rules[0].contains("x1) rect"), "{rules:?}");
        assert!(rules[1].contains(" 1x50) rect"), "{rules:?}");
    }

    #[test]
    fn a_frame_on_the_thin_axis_sets_the_thickness() {
        let offer = Size::new(100, 50);
        let thick = Modifiers::frame(Divider::new().ink(Ink::Grey), NATURAL.height(3));
        assert_eq!(
            drawn(thick, offer),
            ["shape       (20,30 100x3) rect fill grey"]
        );
        let row =
            hstack![0; Modifiers::<()>::frame(Divider::new(), NATURAL.width(2)), Text::new("a")];
        assert_eq!(drawn(row, offer)[0], "shape       (20,30 2x50) rect fill");
    }

    #[test]
    fn a_divider_with_no_length_draws_nothing() {
        let unbounded = crate::layout::INFINITY;
        assert!(drawn(hstack![0; Divider::new()], Size::new(100, unbounded)).is_empty());
        assert!(drawn(Divider::new(), Size::new(0, 50)).is_empty());
    }

    /// Any modifier between the frame and the divider is harmless; a
    /// bounded frame fixes nothing; the nearest frame wins; a stack in
    /// between ends the frame's reach.
    #[test]
    fn the_nearest_fixed_frame_sets_the_thickness() {
        let offer = Size::new(100, 50);
        let reported = Divider::new()
            .describe(Description::none())
            .frame(NATURAL.height(3));
        assert_eq!(
            drawn(reported, offer),
            ["shape       (20,30 100x3) rect fill"]
        );
        let bounded = Modifiers::<()>::frame(Divider::new(), NATURAL.min_height(3));
        assert_eq!(
            drawn(bounded, offer),
            ["shape       (20,31 100x1) rect fill"]
        );
        let pinned = Modifiers::<()>::frame(Divider::new(), NATURAL.min_height(4).max_height(4));
        assert_eq!(
            drawn(pinned, offer),
            ["shape       (20,30 100x4) rect fill"]
        );
        let nested =
            Modifiers::<()>::frame(Divider::new(), NATURAL.height(2)).frame(NATURAL.height(6));
        assert_eq!(
            drawn(nested, offer),
            ["shape       (20,32 100x2) rect fill"]
        );
        let inner_bounded =
            Modifiers::<()>::frame(Divider::new(), NATURAL.min_height(1)).frame(NATURAL.height(6));
        assert_eq!(
            drawn(inner_bounded, offer),
            ["shape       (20,32 100x1) rect fill"]
        );
        let column = vstack![0; Divider::new()].frame(NATURAL.height(9));
        assert_eq!(
            drawn(column, offer),
            ["shape       (20,34 100x1) rect fill"]
        );
    }

    /// Reported as one rule, which way it runs, and not as the rectangle
    /// that draws it.
    #[cfg(feature = "inspect")]
    #[test]
    fn a_divider_reports_one_rule() {
        fn vertical(view: impl View<()>) -> Option<String> {
            drawn(view, Size::new(100, 50));
            let reports = testing::descriptions();
            let kinds: Vec<_> = reports.iter().map(|report| report.kind.as_str()).collect();
            assert_eq!(kinds, ["rule"], "{reports:?}");
            reports[0].prop("vertical").map(str::to_owned)
        }
        assert_eq!(vertical(Divider::new()).as_deref(), Some("no"));
        assert_eq!(vertical(hstack![0; Divider::new()]).as_deref(), Some("yes"));
    }
}
