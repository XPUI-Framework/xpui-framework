//! A label and its value sharing one line: [`Shared`].

use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};

/// A label on the leading edge and its value on the trailing edge, `gap`
/// apart, sharing the width they are offered as an e-reader's rows do: each
/// keeps its width while both fit; past that the value keeps what it needs
/// up to half the line, or all the label leaves when that is more, and the
/// label is offered the rest. A value that is cut keeps twice the gap from
/// its label, so the two never read as one phrase. A line too narrow for
/// the gap gives the gap up: the value stays on the trailing edge.
///
/// Not public: what [`LabeledContent`](crate::LabeledContent) is made of.
pub(crate) struct Shared<L, V> {
    label: L,
    value: V,
    gap: i32,
    measured: Size,
}

/// `label`, then `value` against the trailing edge, `gap` apart.
pub(crate) fn shared<M>(
    label: impl View<M>,
    value: impl View<M>,
    gap: i32,
) -> Shared<impl Node<M>, impl Node<M>> {
    Shared {
        label: View::lower(label, Seal),
        value: View::lower(value, Seal),
        gap,
        measured: Size::ZERO,
    }
}

/// What the value is given of a line `width` wide, beside a label `label`
/// wide and a `gap`, and the gap kept: all it needs while everything fits;
/// else what it needs, up to half the line or all the label leaves when that
/// is more, and a value cut to that keeps twice the gap.
fn value_share(width: i32, label: i32, value: i32, gap: i32) -> (i32, i32) {
    if label.saturating_add(gap).saturating_add(value) <= width {
        return (value, gap);
    }
    if value <= width / 2 {
        return (value, gap);
    }
    let gap = gap.saturating_mul(2);
    (value.min((width / 2).max(width - label - gap)).max(0), gap)
}

#[cfg(not(feature = "engine"))]
impl<L: Node<M>, V: Node<M>, M> crate::view::engine::ANode<M> for Shared<L, V> {}
impl<L: Node<M>, V: Node<M>, M> Node<M> for Shared<L, V> {
    fn measure(&mut self, available: Size) {
        let width = available.width.max(0);
        self.label.measure(available);
        self.value.measure(available);
        let (share, gap) = value_share(
            width,
            self.label.size().width,
            self.value.size().width,
            self.gap,
        );
        self.value.measure(Size::new(share, available.height));
        let left = (width - self.value.size().width - gap).max(0);
        self.label.measure(Size::new(left, available.height));
        let height = self.label.size().height.max(self.value.size().height);
        self.measured = Size::new(width, height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let (label, value) = self.places(origin);
        self.label.render(label);
        self.value.render(value);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let (label, value) = self.places(origin);
        self.label.interactions(label, out);
        self.value.interactions(value, out);
    }
}

impl<L, V> Shared<L, V> {
    /// Where the label and the value go: the label on the leading edge, the
    /// value on the trailing one, each centred down the line.
    fn places<M>(&self, origin: Point) -> (Point, Point)
    where
        L: Node<M>,
        V: Node<M>,
    {
        let height = self.measured.height;
        let (label, value) = (Node::<M>::size(&self.label), Node::<M>::size(&self.value));
        (
            Point::new(origin.x, origin.y + (height - label.height) / 2),
            Point::new(
                origin.x + self.measured.width - value.width,
                origin.y + (height - value.height) / 2,
            ),
        )
    }
}

impl<L: Node<M>, V: Node<M>, M> View<M> for Shared<L, V> {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests {
    use super::value_share;

    /// Each keeps its width while both fit; a long value takes what a short
    /// label leaves, twice the gap from it; a short value keeps its width
    /// and the gap; two long ones have half.
    #[test]
    fn a_label_and_its_value_share_the_line() {
        assert_eq!(value_share(100, 30, 40, 8), (40, 8), "both fit");
        assert_eq!(
            value_share(100, 20, 200, 8),
            (64, 16),
            "a short label leaves the rest, a clear gap from the value"
        );
        assert_eq!(
            value_share(100, 200, 20, 8),
            (20, 8),
            "a short value keeps its width"
        );
        assert_eq!(
            value_share(100, 200, 200, 8),
            (50, 16),
            "two long ones: half each"
        );
        assert_eq!(
            value_share(14, 60, 14, 8),
            (7, 16),
            "too narrow for the gap: half"
        );
    }
}
