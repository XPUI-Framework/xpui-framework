//! Many views from one closure, pushed into a stack as its children, or
//! handed to a [`LazyVStack`](crate::LazyVStack) to build as they show.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Children, Interactions, Node, View};

/// A view for each item: the items and the closure that makes one, kept
/// until something builds them.
///
/// Pushed into a [`VStack`](crate::VStack), [`HStack`](crate::HStack) or
/// [`ZStack`](crate::ZStack), it becomes that stack's children, every one
/// built when the tree is, spaced and aligned as the stack's own. Standing
/// alone it lays them out top to bottom. Over a range of indices, handed to a
/// [`LazyVStack`](crate::LazyVStack), only the rows in sight are built.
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
pub struct ForEach<I, F> {
    pub(crate) items: I,
    pub(crate) make: F,
}

impl<I: IntoIterator, F> ForEach<I, F> {
    /// The view `make` builds for each of `items`.
    pub fn new<E>(items: I, make: F) -> Self
    where
        F: Fn(I::Item) -> E,
    {
        ForEach { items, make }
    }
}

impl<M, I, F, E> View<M> for ForEach<I, F>
where
    I: IntoIterator,
    F: Fn(I::Item) -> E,
    E: View<M>,
{
    fn body(self) -> impl View<M> {
        spread(self)
    }

    #[inline(always)]
    fn lower(self, _: Seal) -> impl Node<M> {
        spread(self)
    }
}

/// What a [`ForEach`] lowers to: its items, each lowered by `build` when a
/// stack takes them or when it is laid out on its own.
pub(crate) struct Spread<I, G, N> {
    items: Option<I>,
    build: G,
    /// Built on the first measure, when it stands alone.
    nodes: Vec<N>,
    measured: Size,
}

fn spread<M, I, F, E>(each: ForEach<I, F>) -> impl Node<M> + View<M>
where
    I: IntoIterator,
    F: Fn(I::Item) -> E,
    E: View<M>,
{
    let make = each.make;
    let build = move |item| View::lower(make(item), Seal);
    Spread {
        items: Some(each.items),
        nodes: none_from(&build),
        build,
        measured: Size::ZERO,
    }
}

/// An empty list of what `build` makes, so the node's type is named by it.
fn none_from<A, N>(_: &impl Fn(A) -> N) -> Vec<N> {
    Vec::new()
}

impl<I: IntoIterator, G: Fn(I::Item) -> N, N> Spread<I, G, N> {
    /// Its views, built if they are not yet.
    fn built(&mut self) -> &mut Vec<N> {
        if let Some(items) = self.items.take() {
            self.nodes.extend(items.into_iter().map(&self.build));
        }
        &mut self.nodes
    }

    /// Its views, each in a box of its own, for a stack to take.
    fn boxed<'b, M>(&mut self) -> Vec<Box<dyn Node<M> + 'b>>
    where
        N: Node<M> + 'b,
    {
        match self.items.take() {
            Some(items) => items
                .into_iter()
                .map(|item| (self.build)(item).into_box())
                .collect(),
            None => self.nodes.drain(..).map(Node::into_box).collect(),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M, I, G, N> crate::view::engine::ANode<M> for Spread<I, G, N>
where
    I: IntoIterator,
    G: Fn(I::Item) -> N,
    N: Node<M>,
{
}
impl<M, I, G, N> Node<M> for Spread<I, G, N>
where
    I: IntoIterator,
    G: Fn(I::Item) -> N,
    N: Node<M>,
{
    fn measure(&mut self, available: Size) {
        let mut size = Size::ZERO;
        for child in self.built() {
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
        for child in &self.nodes {
            child.render(at);
            at = at.offset(0, child.size().height);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let mut at = origin;
        for child in &mut self.nodes {
            child.interactions(at, out);
            at = at.offset(0, child.size().height);
        }
    }

    fn take_many<'b>(&mut self) -> Option<Vec<Box<dyn Node<M> + 'b>>>
    where
        Self: 'b,
    {
        Some(self.boxed())
    }

    fn into_children<'b>(mut self) -> Children<'b, Self, M>
    where
        Self: 'b,
    {
        Children::Many(self.boxed())
    }

    /// Straight into the stack's own list: built one at a time, with no list
    /// of their own on the way.
    fn push_into<'b>(mut self, children: &mut Vec<Box<dyn Node<M> + 'b>>)
    where
        Self: 'b,
    {
        match self.items.take() {
            Some(items) => {
                for item in items {
                    children.push((self.build)(item).into_box());
                }
            }
            None => children.extend(self.nodes.drain(..).map(Node::into_box)),
        }
    }
}

impl<M, I, G, N> View<M> for Spread<I, G, N>
where
    I: IntoIterator,
    G: Fn(I::Item) -> N,
    N: Node<M>,
{
    crate::view::primitive!(M);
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
        use crate::layout::Modifiers;
        use crate::view::Either;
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
        let mut column =
            Node::<()>::into_box(View::lower(ForEach::new(["x", "yy"], Text::new), Seal));
        column.measure(Size::new(300, 300));
        assert_eq!(column.size(), Size::new(12, 34));
        column.render(Point::ORIGIN);
        let ys: Vec<i32> = testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                crate::testing::DrawOp::Text { origin, .. } => Some(origin.y),
                _ => None,
            })
            .collect();
        assert_eq!(ys, [0, 17], "one under the other");
        let mut layers: ZStack<()> = zstack![ForEach::new(0..2, |_| Text::new("z"))];
        layers.measure(Size::new(300, 300));
        assert_eq!(layers.size(), Size::new(6, 17), "laid over one another");
        let empty: crate::VStack<()> = vstack![0; ForEach::new(0..0, |_: i32| Text::new(""))];
        let _ = empty;
    }
}
