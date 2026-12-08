//! Flexible empty space.

use crate::geometry::{Point, Size};
use crate::view::{Element, Node, Stacking};

/// Absorbs the space its siblings do not use, pushing whatever follows to the
/// far end of the stack.
///
/// A stack measures spacers only after its fixed children, against just the
/// leftover space — so a spacer never pushes content past the edge.
///
/// ```rust
/// # use xpui::{Spacer, Text, VStack, vstack};
/// # xpui::testing::install();
/// # let header = Text::new("Storage");
/// # let body = Text::new("12 books");
/// # let footer = Text::new("182 KB free");
/// # let _: VStack<()> =
/// // pushes the footer to the bottom of the band
/// vstack![12; header, body, Spacer::new(), footer]
/// # ;
/// ```
#[derive(Default)]
pub struct Spacer {
    measured: Size,
}

impl Spacer {
    /// A spacer that takes whatever its stack has left.
    pub fn new() -> Self {
        Spacer::default()
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Spacer {}
impl<M> Node<M> for Spacer {
    fn measure(&mut self, available: Size) {
        self.measured = available;
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, _origin: Point) {}

    /// Flexible, and not counted across: a spacer records whatever it was
    /// offered, including across the stacking axis, and letting that count
    /// would make an `HStack` as tall as the space it was offered instead of
    /// as tall as its content.
    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: true,
            counts_across: false,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Spacer {}
impl<M> Element<M> for Spacer {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
