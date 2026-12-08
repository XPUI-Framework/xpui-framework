//! A touch that acts as the Back key, for a control drawn for a finger.

use crate::geometry::{Point, Size};
use crate::view::{Element, InputMask, Interactions, Node, Stacking, Trigger};

/// A view whose touch acts as the Back key: built by
/// [`on_touch_back`](crate::Modifiers::on_touch_back).
///
/// The screen is finished, or the dialog that is up is dismissed, and the
/// screen is sent nothing. It adds no focus stop: a key already has Back.
pub struct BackTap<V> {
    child: V,
}

impl<V> BackTap<V> {
    /// `child`, acting as the Back key when touched.
    pub(crate) fn new(child: V) -> Self {
        BackTap { child }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for BackTap<V> {}
impl<V: Node<M>, M> Node<M> for BackTap<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        // Before the child, as a tappable does, so a control inside still
        // resolves where both reach.
        let drawn = self.child.bounds(origin);
        out.declare(drawn, InputMask::TAP.union(InputMask::GROWN), Trigger::Back);
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for BackTap<V> {}
impl<V: Node<M>, M> Element<M> for BackTap<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::{Point, Size};
    use crate::testing::{self, Node};
    use crate::view::{InputMask, Interactions, Trigger};
    use crate::{Modifiers, Text};

    /// A touch on it is the Back key, it is no focus stop, and its target is
    /// grown for a finger as a tappable's is.
    #[test]
    fn a_touch_on_it_is_the_back_key_and_no_focus_stop() {
        testing::install();
        let mut node = testing::lower::<u8>(Text::new("Back").on_touch_back());
        node.measure(Size::new(200, 100));
        let mut out = Interactions::new(0);
        node.interactions(Point::new(10, 20), &mut out);
        assert_eq!(out.items().len(), 1);
        let item = &out.items()[0];
        assert!(matches!(item.trigger, Trigger::Back));
        assert_eq!(item.mask, InputMask::TAP.union(InputMask::GROWN));
        assert_eq!(out.focusable_count(), 0, "no focus stop");
        let drawn = crate::geometry::Rect {
            origin: Point::new(10, 20),
            size: node.size(),
        };
        assert_eq!(item.rect, drawn);
        let finger = crate::layout::touch_area(drawn);
        assert_eq!(item.reach(), finger, "grown for a finger");
    }
}
