//! One of two elements, chosen when the body is built.

use crate::geometry::{Point, Size};
use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::view::{Children, Element, Interactions, Node, Stacking};

/// One of two elements: what an `if` or a `match` in a body returns when its
/// arms build different types.
pub enum Either<First, Second> {
    /// The first arm's.
    First(First),
    /// The second arm's.
    Second(Second),
}

/// The node an [`Either`] lowers to.
#[doc(hidden)]
pub enum Chosen<First, Second> {
    /// The first arm's node.
    First(First),
    /// The second arm's node.
    Second(Second),
}

#[cfg(not(feature = "engine"))]
impl<M, First: Node<M>, Second: Node<M>> crate::view::engine::ANode<M> for Chosen<First, Second> {}
impl<M, First: Node<M>, Second: Node<M>> Node<M> for Chosen<First, Second> {
    fn measure(&mut self, available: Size) {
        match self {
            Chosen::First(first) => first.measure(available),
            Chosen::Second(second) => second.measure(available),
        }
    }

    fn size(&self) -> Size {
        match self {
            Chosen::First(first) => first.size(),
            Chosen::Second(second) => second.size(),
        }
    }

    fn render(&self, origin: Point) {
        match self {
            Chosen::First(first) => first.render(origin),
            Chosen::Second(second) => second.render(origin),
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        match self {
            Chosen::First(first) => first.interactions(origin, out),
            Chosen::Second(second) => second.interactions(origin, out),
        }
    }

    fn stacking(&self) -> Stacking {
        match self {
            Chosen::First(first) => first.stacking(),
            Chosen::Second(second) => second.stacking(),
        }
    }

    fn into_children<'a>(self) -> Children<'a, Self, M>
    where
        Self: 'a,
    {
        match self {
            Chosen::First(first) => match first.into_children() {
                Children::One(first) => Children::One(Chosen::First(first)),
                Children::Many(nodes) => Children::Many(nodes),
            },
            Chosen::Second(second) => match second.into_children() {
                Children::One(second) => Children::One(Chosen::Second(second)),
                Children::Many(nodes) => Children::Many(nodes),
            },
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M, First: Element<M>, Second: Element<M>> crate::view::engine::AnElement<M>
    for Either<First, Second>
{
}
impl<M, First: Element<M>, Second: Element<M>> Element<M> for Either<First, Second> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        match self {
            Either::First(first) => Chosen::First(first.lower()),
            Either::Second(second) => Chosen::Second(second.lower()),
        }
    }
}

/// An element that may not be there: SwiftUI's `if` without an `else`. In a
/// stack, `None` is no child at all, so it leaves no gap either.
#[cfg(not(feature = "engine"))]
impl<M, Inner: Node<M>> crate::view::engine::ANode<M> for Option<Inner> {}
impl<M, Inner: Node<M>> Node<M> for Option<Inner> {
    fn measure(&mut self, available: Size) {
        if let Some(inner) = self {
            inner.measure(available)
        }
    }

    fn size(&self) -> Size {
        self.as_ref().map_or(Size::ZERO, Node::size)
    }

    fn render(&self, origin: Point) {
        if let Some(inner) = self {
            inner.render(origin)
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(inner) = self {
            inner.interactions(origin, out)
        }
    }

    /// Neither flexible nor counted across when there is nothing.
    fn stacking(&self) -> Stacking {
        self.as_ref().map_or(
            Stacking {
                flexible: false,
                counts_across: false,
            },
            Node::stacking,
        )
    }

    fn into_children<'a>(self) -> Children<'a, Self, M>
    where
        Self: 'a,
    {
        match self {
            None => Children::Many(Vec::<Box<dyn Node<M> + 'a>>::new()),
            Some(inner) => match inner.into_children() {
                Children::One(inner) => Children::One(Some(inner)),
                Children::Many(nodes) => Children::Many(nodes),
            },
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M, Inner: Element<M>> crate::view::engine::AnElement<M> for Option<Inner> {}
impl<M, Inner: Element<M>> Element<M> for Option<Inner> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self.map(Element::lower)
    }
}
