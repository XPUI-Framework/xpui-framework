//! Many views from one closure, pushed into a stack as its children.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::geometry::{Point, Size};
use crate::view::{Children, Interactions, View};

/// A view for each item, pushed into a stack as that many children.
///
/// Built once, when the tree is: pushed into a [`VStack`](crate::VStack),
/// [`HStack`](crate::HStack) or [`ZStack`](crate::ZStack), it becomes that
/// stack's children, spaced and aligned as the stack's own. Standing alone it
/// lays them out top to bottom.
///
/// ```rust
/// # use xpui::{ForEach, Text, VStack, vstack};
/// # xpui::testing::install();
/// let shelves = ["Reading", "Finished", "Later"];
/// let list: VStack<()> = vstack![8;
///     Text::new("Shelves").bold(),
///     ForEach::new(shelves, Text::new),
/// ];
/// ```
pub struct ForEach<M> {
    children: Vec<Box<dyn View<M>>>,
    measured: Size,
}

impl<M: 'static> ForEach<M> {
    /// The view `make` builds for each of `items`.
    pub fn new<T, V: View<M> + 'static>(
        items: impl IntoIterator<Item = T>,
        make: impl Fn(T) -> V,
    ) -> Self {
        ForEach {
            children: items
                .into_iter()
                .map(|item| Box::new(make(item)) as Box<dyn View<M>>)
                .collect(),
            measured: Size::ZERO,
        }
    }
}

impl<M> View<M> for ForEach<M> {
    fn measure(&mut self, available: Size) {
        let mut size = Size::ZERO;
        for child in &mut self.children {
            child.measure(available);
            size = Size::new(
                size.width.max(child.size().width),
                size.height + child.size().height,
            );
        }
        self.measured = size;
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let mut at = origin;
        for child in &self.children {
            child.render(at);
            at = at.offset(0, child.size().height);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let mut at = origin;
        for child in &mut self.children {
            child.interactions(at, out);
            at = at.offset(0, child.size().height);
        }
    }

    fn into_children(self) -> Children<Self, M> {
        Children::Many(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HStack, Text, ZStack, hstack, testing, vstack, zstack};

    #[test]
    fn pushed_into_a_stack_it_becomes_its_children() {
        testing::install();
        testing::reset();
        let mut row: HStack<()> =
            hstack![10; Text::new("a"), ForEach::new(0..3, |_| Text::new("bb"))];
        row.measure(Size::new(300, 100));
        // "a" is 6 wide, then three of 12, with 10 between each of the four.
        assert_eq!(row.size(), Size::new(6 + 3 * 12 + 3 * 10, 17));
        row.render(Point::ORIGIN);
        let xs: Vec<i32> = testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                crate::testing::DrawOp::Text { origin, .. } => Some(origin.x),
                _ => None,
            })
            .collect();
        assert_eq!(xs, [0, 16, 38, 60]);
    }

    #[test]
    fn standing_alone_it_is_a_column() {
        testing::install();
        let mut column: ForEach<()> = ForEach::new(["x", "yy"], Text::new);
        column.measure(Size::new(300, 300));
        assert_eq!(column.size(), Size::new(12, 34));
        let mut layers: ZStack<()> = zstack![ForEach::new(0..2, |_| Text::new("z"))];
        layers.measure(Size::new(300, 300));
        assert_eq!(layers.size(), Size::new(6, 17), "laid over one another");
        let empty: crate::VStack<()> = vstack![0; ForEach::new(0..0, |_: i32| Text::new(""))];
        let _ = empty;
    }
}
