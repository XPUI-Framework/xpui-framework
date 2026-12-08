//! Many views from one closure, pushed into a stack as its children.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::geometry::{Point, Size};
use crate::view::{Children, Element, Interactions, Node};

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
pub struct ForEach<'a, M> {
    children: Vec<Box<dyn Node<M> + 'a>>,
    measured: Size,
}

impl<'a, M: 'a> ForEach<'a, M> {
    /// The element `make` builds for each of `items`.
    pub fn new<T, E: Element<M> + 'a>(
        items: impl IntoIterator<Item = T>,
        make: impl Fn(T) -> E,
    ) -> Self {
        ForEach {
            children: items
                .into_iter()
                .map(|item| Box::new(Element::lower(make(item))) as Box<dyn Node<M> + 'a>)
                .collect(),
            measured: Size::ZERO,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<'a, M> crate::view::engine::ANode<M> for ForEach<'a, M> {}
impl<'a, M> Node<M> for ForEach<'a, M> {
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

    fn take_many<'b>(&mut self) -> Option<Vec<Box<dyn Node<M> + 'b>>>
    where
        Self: 'b,
    {
        Some(core::mem::take(&mut self.children))
    }

    fn into_children<'b>(self) -> Children<'b, Self, M>
    where
        Self: 'b,
    {
        Children::Many(self.children)
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for ForEach<'_, M> {}
impl<M> Element<M> for ForEach<'_, M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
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

    /// Chosen in a branch, boxed, mapped or optional, it is still the
    /// stack's children: none of them turns it into a column.
    #[test]
    fn wrapped_it_is_still_the_stacks_children() {
        use crate::view::{Either, ViewExt};
        testing::install();
        let three = || ForEach::new(0..3, |_| Text::new("bb"));
        let wide = Size::new(6 + 3 * 12 + 3 * 10, 17);
        let mut chosen: HStack<()> = hstack![10; Text::new("a"), Either::<_, Text>::First(three())];
        chosen.measure(Size::new(300, 100));
        assert_eq!(chosen.size(), wide, "in an `Either`");
        let mut boxed: HStack<()> = hstack![10; Text::new("a"), three().boxed()];
        boxed.measure(Size::new(300, 100));
        assert_eq!(boxed.size(), wide, "boxed");
        let mut mapped: HStack<u8> = hstack![10; Text::new("a"), three().map(|()| 1u8)];
        mapped.measure(Size::new(300, 100));
        assert_eq!(mapped.size(), wide, "mapped");
        let mut some: HStack<()> = hstack![10; Text::new("a"), Some(three())];
        some.measure(Size::new(300, 100));
        assert_eq!(some.size(), wide, "in a `Some`");
        let mut none: HStack<()> = hstack![10; Text::new("a"), None::<Text>, Text::new("a")];
        none.measure(Size::new(300, 100));
        assert_eq!(
            none.size(),
            Size::new(6 + 10 + 6, 17),
            "`None` is no child, and no gap"
        );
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
