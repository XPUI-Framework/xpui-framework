//! The engine: the node every element lowers to, which the runtime measures,
//! walks and paints. Only XPUI's primitives are nodes.
//!
//! The module is private, so outside the crate the traits here cannot be
//! named: an application can neither implement [`Node`] nor call its methods,
//! and every component it writes is a [`View`](crate::View). Two seals keep
//! the two doors apart: [`AnElement`] admits every `View` and every
//! primitive, [`ANode`] admits primitives only, so a type that is a `View`
//! cannot also be a node.
//!
//! The `engine` feature opens both seals and names `Node` at the crate root.
//! It exists for the applications still written against the engine, and goes
//! when the last of them is a composition.

use alloc::boxed::Box;

use super::Interactions;
use crate::geometry::{Point, Rect, Size};

/// What may be an [`Element`](crate::Element): a [`View`](crate::View) or a
/// primitive.
pub trait AnElement<M> {}

/// What may be a [`Node`]: a primitive.
pub trait ANode<M> {}

#[cfg(not(feature = "engine"))]
impl<V: crate::View> AnElement<V::Message> for V {}

#[cfg(feature = "engine")]
impl<M, T: ?Sized> AnElement<M> for T {}

#[cfg(feature = "engine")]
impl<M, T: ?Sized> ANode<M> for T {}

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

    /// The children this view stands for when pushed into a stack: itself,
    /// unless it is a [`ForEach`](crate::ForEach).
    #[doc(hidden)]
    fn into_children<'a>(self) -> Children<'a, Self, M>
    where
        Self: Sized + 'a,
    {
        Children::One(self)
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
pub enum Children<'a, V, M> {
    /// The view itself.
    One(V),
    /// Views to push one after another in its place.
    Many(alloc::vec::Vec<Box<dyn Node<M> + 'a>>),
}
