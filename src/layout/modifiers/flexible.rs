//! Makes any view absorb the space its siblings leave.

use crate::geometry::{Point, Size};
use crate::view::{Element, Interactions, Node, Stacking};

/// Makes any view absorb leftover space along its parent's stacking axis.
///
/// Built by [`flexible`](crate::Modifiers::flexible).
///
/// A slider between fixed `-` and `+` glyphs needs this: without it the slider
/// reports its natural size and the row does not fill the width.
///
/// ```rust
/// # use xpui::{HStack, Modifiers, Reading, Slider, Text, hstack};
/// # xpui::testing::install();
/// # let (gap, v) = (8, 40);
/// # let (minus, plus) = (Text::new("-"), Text::new("+"));
/// # let _: HStack<()> =
/// // the slider takes whatever the -/+ glyphs leave
/// hstack![gap; minus, Slider::new(Reading { value: v, max: 100 }).flexible(), plus]
/// # ;
/// ```
pub struct Flexible<V> {
    child: V,
}

impl<V> Flexible<V> {
    /// `child`, grown into whatever its stack has left.
    pub(crate) fn new(child: V) -> Self {
        Flexible { child }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Flexible<V> {}
impl<V: Node<M>, M> Node<M> for Flexible<V> {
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
        self.child.interactions(origin, out);
    }

    /// Flexible. Making a view flexible says nothing about whether it draws
    /// anything, so whether it counts across is still the child's to say.
    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: true,
            ..self.child.stacking()
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Flexible<V> {}
impl<V: Node<M>, M> Element<M> for Flexible<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
