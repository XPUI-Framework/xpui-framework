//! The engine: the node every view lowers to, which the runtime measures,
//! walks and paints. Only XPUI's primitives are nodes.
//!
//! The module is private. [`Seal`] is the argument of
//! [`View::lower`](crate::View::lower), so only XPUI can lower a view or say
//! what a primitive lowers to, and every component an application writes is
//! a [`View`](crate::View). Outside XPUI, [`Node`] is a name signatures show
//! (`Tappable<impl Node<M>, M>`) but nothing can implement or call: its
//! supertrait [`ANode`], which nothing outside can name, is implemented by
//! XPUI's primitives alone, so a type that is a `View` cannot also be a node.
//!
//! The `engine` feature names `Node` and `Seal` at the crate root and
//! implements `ANode` for every type, so a type outside may implement `Node`.
//! It is for the applications still written against the engine, and goes,
//! with that way in, in a later release, once the last is a composition.

use alloc::boxed::Box;

use super::Interactions;
use crate::geometry::{Point, Rect, Size};

/// The argument that makes [`View::lower`](crate::View::lower) XPUI's to
/// call and to override: outside the crate it cannot be named, so it cannot
/// be made.
#[derive(Clone, Copy, Debug)]
pub struct Seal;

/// What may be a [`Node`]: a primitive.
pub trait ANode<M> {}

#[cfg(feature = "engine")]
impl<M, T: ?Sized> ANode<M> for T {}

/// The two methods of a primitive's [`View`](crate::View) impl: its body is
/// itself, and it lowers to itself.
macro_rules! primitive {
    ($message:ty) => {
        #[inline(always)]
        fn body(self) -> impl $crate::View<$message> {
            self
        }

        #[inline(always)]
        fn lower(self, _: $crate::view::engine::Seal) -> impl $crate::view::engine::Node<$message> {
            self
        }
    };
}
pub(crate) use primitive;

/// A node in the UI tree.
///
/// Generic over the screen's message type: a widget carries values of `M` and
/// hands them back when touched, so a screen matches on its own enum instead of
/// translating opaque ids. Layout runs in three passes:
///
/// 1. [`measure`](Node::measure) — records the size this view wants.
/// 2. [`interactions`](Node::interactions) — declares interactive regions at
///    their final positions, and learns which one has focus.
/// 3. [`render`](Node::render) — paints.
///
/// Passes 2 and 3 walk the same geometry. A container must place children
/// identically in both, or a touch lands on the control next door.
pub trait Node<M>: ANode<M> {
    /// Compute and store the size this view wants within `available`.
    fn measure(&mut self, available: Size);

    /// The size recorded by the most recent [`measure`](Node::measure).
    fn size(&self) -> Size;

    /// Paint with the view's top-left corner at `origin`.
    fn render(&self, origin: Point);

    /// Declare any interactive regions, given this view sits at `origin`.
    ///
    /// Non-interactive leaves keep the default and declare nothing.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let _ = (origin, out);
    }

    /// How this view takes part in the layout of the stack it is in:
    /// [`Stacking::FIXED`] unless it says otherwise.
    ///
    /// One method for both answers, so a view is one entry in its type's
    /// table rather than two, and a modifier forwards both in one call.
    fn stacking(&self) -> Stacking {
        Stacking::FIXED
    }

    /// This view's own bounds when placed at `origin`.
    ///
    /// Not in the vtable (`Self: Sized`): every caller knows the view's type,
    /// and a vtable entry would link a copy for every view an app boxes.
    fn bounds(&self, origin: Point) -> Rect
    where
        Self: Sized,
    {
        Rect {
            origin,
            size: self.size(),
        }
    }

    /// The many children a boxed [`ForEach`](crate::ForEach) stands for,
    /// taken out of it; `None` for every other node. What lets a stack
    /// spread a `ForEach` that was boxed.
    #[doc(hidden)]
    fn take_many<'a>(&mut self) -> Option<alloc::vec::Vec<alloc::boxed::Box<dyn Node<M> + 'a>>>
    where
        Self: 'a,
    {
        None
    }

    /// This node in a box of its own, for a parent that holds its children
    /// boxed. A node that only chooses between others (an `Either`, an
    /// `Option`, an [`AnyView`](crate::AnyView)) boxes what it chose, or
    /// hands over the box it already is, so the choosing node never has a
    /// box, a table or passes of its own.
    #[doc(hidden)]
    fn into_box<'a>(self) -> alloc::boxed::Box<dyn Node<M> + 'a>
    where
        Self: Sized + 'a,
    {
        alloc::boxed::Box::new(self)
    }

    /// The children this view stands for when pushed into a stack: itself,
    /// unless it is a [`ForEach`](crate::ForEach).
    #[doc(hidden)]
    fn into_children<'a>(self) -> Children<'a, Self, M>
    where
        Self: Sized + 'a,
    {
        Children::One(self)
    }

    /// Adds the children this view stands for to a stack's `children`. An
    /// `Option` adds its view's, or none: no box for the absent case.
    #[doc(hidden)]
    fn push_into<'a>(self, children: &mut alloc::vec::Vec<Box<dyn Node<M> + 'a>>)
    where
        Self: Sized + 'a,
    {
        match self.into_children() {
            Children::One(node) => children.push(node.into_box()),
            Children::Many(nodes) => children.extend(nodes),
        }
    }
}

/// How a view takes part in the layout of the stack it is in: the two
/// answers [`Node::stacking`] gives.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Stacking {
    /// Whether the view absorbs leftover space along the stacking axis.
    ///
    /// Flexible views are measured in a second pass, against only what the
    /// fixed-size siblings left behind.
    pub flexible: bool,
    /// Whether the view's measured size counts towards its parent's extent
    /// *across* the stacking axis.
    ///
    /// Only [`Spacer`](crate::Spacer) says no. A spacer is offered the full
    /// cross extent and records it, so counting it would make an `HStack` as
    /// tall as the space it was offered rather than as tall as its content.
    pub counts_across: bool,
}

impl Stacking {
    /// Measured first, at the size it asks for, and counted across.
    pub const FIXED: Stacking = Stacking {
        flexible: false,
        counts_across: true,
    };
    /// Given what the fixed views leave, and counted across.
    pub const FLEXIBLE: Stacking = Stacking {
        flexible: true,
        counts_across: true,
    };
}

/// What a view pushed into a stack becomes: itself, or the many views a
/// [`ForEach`](crate::ForEach) built. Inside the engine, so no application
/// can reach the nodes it holds.
///
/// Its own tag, never a niche in the view: a [`Text`](crate::Text) holding a
/// `String` would lend its capacity as the tag, and every push of one would
/// then test at run time, and carry the code for, a `Many` it can never be.
#[repr(u8)]
pub enum Children<'a, V, M> {
    /// The view itself.
    One(V),
    /// Views to push one after another in its place.
    Many(alloc::vec::Vec<Box<dyn Node<M> + 'a>>),
}

#[cfg(test)]
mod tests {
    use super::Children;
    use crate::widgets::Text;
    use core::mem::size_of;

    /// The tag is the enum's own: with a niche in the text's bytes, no push
    /// of a text could know it is one view until it ran.
    #[test]
    fn children_carry_their_own_tag() {
        assert!(
            size_of::<Children<'static, Text<'static>, ()>>() > size_of::<Text<'static>>(),
            "`Children` took a niche in its view: keep `#[repr(u8)]` on it"
        );
    }
}
