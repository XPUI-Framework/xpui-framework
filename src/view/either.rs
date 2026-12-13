//! One of two views, chosen when the body is built.

use crate::geometry::{Point, Size};
use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::view::engine::Seal;
use crate::view::{Children, Interactions, Node, Stacking, View};

/// One of two views: what an `if` or a `match` in a body returns when its
/// arms build different types.
///
/// Two arms only. For three or more, box each arm with
/// [`.boxed()`](crate::Modifiers::boxed) into an [`AnyView`](crate::AnyView):
/// an `Either` nested in another makes a larger image than the allocation
/// it saves.
///
/// ```rust
/// # use xpui::{Either, Modifiers, Text, View};
/// # #[derive(Clone)]
/// # enum Msg { Retry }
/// fn status(failed: bool) -> impl View<Msg> {
///     if failed {
///         Either::First(Text::new("Could Not Load").on_tap(Msg::Retry))
///     } else {
///         Either::Second(Text::new("Loaded"))
///     }
/// }
/// # xpui::testing::install();
/// # let _ = (status(true), status(false));
/// ```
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
// Each method is one match that forwards to an arm: inlined, the match joins
// the caller's and no forwarding function is kept for each pair of arm types.
impl<M, First: Node<M>, Second: Node<M>> Node<M> for Chosen<First, Second> {
    #[inline(always)]
    fn measure(&mut self, available: Size) {
        match self {
            Chosen::First(first) => first.measure(available),
            Chosen::Second(second) => second.measure(available),
        }
    }

    #[inline(always)]
    fn size(&self) -> Size {
        match self {
            Chosen::First(first) => first.size(),
            Chosen::Second(second) => second.size(),
        }
    }

    #[inline(always)]
    fn render(&self, origin: Point) {
        match self {
            Chosen::First(first) => first.render(origin),
            Chosen::Second(second) => second.render(origin),
        }
    }

    #[inline(always)]
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        match self {
            Chosen::First(first) => first.interactions(origin, out),
            Chosen::Second(second) => second.interactions(origin, out),
        }
    }

    #[inline(always)]
    fn stacking(&self) -> Stacking {
        match self {
            Chosen::First(first) => first.stacking(),
            Chosen::Second(second) => second.stacking(),
        }
    }

    #[inline(always)]
    fn into_box<'a>(self) -> Box<dyn Node<M> + 'a>
    where
        Self: 'a,
    {
        match self {
            Chosen::First(first) => first.into_box(),
            Chosen::Second(second) => second.into_box(),
        }
    }

    #[inline(always)]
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

impl<M, First: View<M>, Second: View<M>> View<M> for Either<First, Second> {
    #[inline(always)]
    fn body(self) -> impl View<M> {
        self
    }

    #[inline(always)]
    fn lower(self, _: Seal) -> impl Node<M> {
        match self {
            Either::First(first) => Chosen::First(first.lower(Seal)),
            Either::Second(second) => Chosen::Second(second.lower(Seal)),
        }
    }
}

/// A view that may not be there: SwiftUI's `if` without an `else`. In a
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

    fn into_box<'a>(self) -> Box<dyn Node<M> + 'a>
    where
        Self: 'a,
    {
        match self {
            Some(inner) => inner.into_box(),
            None => Box::new(Nothing),
        }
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

    /// Its view's children, or none: no empty list to extend by, and no box
    /// for an absent view that a present one would carry.
    fn push_into<'a>(self, children: &mut Vec<Box<dyn Node<M> + 'a>>)
    where
        Self: 'a,
    {
        if let Some(inner) = self {
            inner.push_into(children);
        }
    }
}

/// What an absent `Option` boxes to: no size, no paint, not counted across a
/// stack. A box of it allocates nothing.
struct Nothing;

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Nothing {}
impl<M> Node<M> for Nothing {
    fn measure(&mut self, _: Size) {}

    fn size(&self) -> Size {
        Size::ZERO
    }

    fn render(&self, _: Point) {}

    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: false,
            counts_across: false,
        }
    }
}

impl<M, Inner: View<M>> View<M> for Option<Inner> {
    #[inline(always)]
    fn body(self) -> impl View<M> {
        self
    }

    #[inline(always)]
    fn lower(self, _: Seal) -> impl Node<M> {
        self.map(|inner| inner.lower(Seal))
    }
}

#[cfg(test)]
mod tests {
    use super::Either;
    use crate::geometry::Size;
    use crate::layout::Spacer;
    use crate::testing::allocations::allocations;
    use crate::view::engine::Seal;
    use crate::view::{AnyView, Node, View};
    use crate::widgets::Text;
    use alloc::boxed::Box;
    use core::mem::{size_of, size_of_val};

    /// An `Either` in a box of its own holds the branch it chose, at that
    /// branch's size.
    #[test]
    fn a_boxed_either_is_its_branch() {
        let chosen = View::<()>::lower(Either::<Spacer, Text>::First(Spacer::new()), Seal);
        let whole = size_of_val(&chosen);
        let boxed = chosen.into_box();
        assert_eq!(size_of_val(&*boxed), size_of::<Spacer>());
        assert!(size_of::<Spacer>() < whole);
    }

    /// An absent `Option` boxes to nothing: no bytes, no size, and not
    /// counted across a stack, as the `None` it was.
    #[test]
    fn a_boxed_none_is_nothing() {
        let absent = View::<()>::lower(None::<Text>, Seal);
        let mut boxed = None;
        let made = allocations(|| boxed = Some(absent.into_box()));
        assert_eq!(made, 0, "an absent view takes no heap");
        let mut boxed = boxed.expect("boxed");
        assert_eq!(size_of_val(&*boxed), 0);
        boxed.measure(Size::new(100, 100));
        assert_eq!(boxed.size(), Size::ZERO);
        assert!(!boxed.stacking().counts_across);
    }

    /// An `AnyView` hands over the box it already is rather than boxing it
    /// again.
    #[test]
    fn a_boxed_any_view_is_its_own_box() {
        let inner: Box<dyn Node<()>> = Box::new(View::<()>::lower(Text::new("a"), Seal));
        let at = &*inner as *const dyn Node<()> as *const u8;
        let erased = View::<()>::lower(AnyView::from(inner), Seal);
        let mut boxed = None;
        let made = allocations(|| boxed = Some(erased.into_box()));
        assert_eq!(made, 0, "an AnyView is boxed once, not twice");
        let boxed = boxed.expect("boxed");
        assert_eq!(&*boxed as *const dyn Node<()> as *const u8, at);
    }
}
