//! The `View` trait every UI element implements.

mod either;
pub(crate) mod engine;
mod interaction;
mod mapped;
mod trigger;

pub use either::{Chosen, Either};

pub(crate) use interaction::NO_FOCUS;
#[cfg(any(test, feature = "testing"))]
pub(crate) use interaction::Regions;
pub use interaction::{InputMask, Interaction, Interactions};
pub use mapped::{Mapped, ViewExt};
pub use trigger::{Adjust, Reading, Trigger, value_at};

use alloc::boxed::Box;

pub(crate) use engine::Children;
#[cfg(feature = "engine")]
pub use engine::{Node, Stacking};
#[cfg(not(feature = "engine"))]
pub(crate) use engine::{Node, Stacking};

use crate::geometry::{Point, Size};

/// Anything that can stand in a tree: a built-in primitive, or a [`View`].
///
/// What `body` returns and what every container and modifier accepts: the
/// `some View` of this framework. Lowering turns it into the [`Node`] the
/// runtime measures, walks and paints: a primitive is its own node, and a
/// view is the node its body lowers to.
///
/// `impl Element<M>` is SwiftUI's `some View`.
///
/// Only XPUI's primitives are nodes, and outside XPUI the node cannot be
/// named: a component is a `View`, and nothing else stands in a tree. A
/// type of an application's cannot be an element without a body:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0277")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// struct Gauge;
/// fn shown(_: impl xpui::Element<()>) {}
/// shown(Gauge);
/// ```
///
/// nor reach the node its body lowers to, to measure it by hand:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0599")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// # xpui::testing::install();
/// let mut node = xpui::Element::<()>::lower(xpui::Text::new("Battery"));
/// node.measure(xpui::Size::new(480, 800));
/// ```
///
/// nor be a node besides a view, to be placed by hand:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0433")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// struct Gauge;
/// impl xpui::View for Gauge {
///     type Message = ();
///     fn body(self) -> impl xpui::Element<()> { xpui::Text::new("Battery") }
/// }
/// impl xpui::view::engine::Node<()> for Gauge {
///     fn measure(&mut self, _: xpui::Size) {}
///     fn size(&self) -> xpui::Size { xpui::Size::ZERO }
///     fn render(&self, _: xpui::Point) {}
/// }
/// ```
#[diagnostic::on_unimplemented(message = "`{Self}` cannot stand in a tree")]
#[diagnostic::on_unimplemented(note = "a type of yours stands in a tree as `impl View`")]
#[diagnostic::on_unimplemented(note = "an empty `body` returns `()`: return an element")]
pub trait Element<M>: engine::AnElement<M> + Sized {
    /// The node this element is drawn as.
    #[doc(hidden)]
    fn lower(self) -> impl Node<M>;
}

/// A component: a description of part of a screen, written as the
/// composition of other elements.
///
/// Built fresh by its parent's body every frame and consumed by its own:
/// a view holds what it shows (a model, a reference to one, a callback that
/// makes a message), never what it last measured.
pub trait View: Sized {
    /// What this view's controls send.
    type Message;

    /// What this view is made of.
    fn body(self) -> impl Element<Self::Message>;
}

impl<V: View> Element<V::Message> for V {
    #[inline(always)]
    fn lower(self) -> impl Node<V::Message> {
        self.body().lower()
    }
}

/// An element whose type is erased: views of different shapes in one
/// sequence, or a branch that returns one of two.
pub struct AnyElement<'a, M>(Box<dyn Node<M> + 'a>);

#[cfg(not(feature = "engine"))]
impl<'a, M> crate::view::engine::AnElement<M> for Box<dyn Node<M> + 'a> {}
/// A boxed node is an element, so a tree built before lowering existed
/// still composes.
impl<'a, M> Element<M> for Box<dyn Node<M> + 'a> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

impl<'a, M> From<Box<dyn Node<M> + 'a>> for AnyElement<'a, M> {
    fn from(node: Box<dyn Node<M> + 'a>) -> Self {
        AnyElement(node)
    }
}

#[cfg(not(feature = "engine"))]
impl<'a, M: 'a> crate::view::engine::AnElement<M> for AnyElement<'a, M> {}
impl<'a, M: 'a> Element<M> for AnyElement<'a, M> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<'a, M: 'a> crate::view::engine::ANode<M> for AnyElement<'a, M> {}
impl<'a, M: 'a> Node<M> for AnyElement<'a, M> {
    fn measure(&mut self, available: Size) {
        self.0.measure(available)
    }

    fn size(&self) -> Size {
        self.0.size()
    }

    fn render(&self, origin: Point) {
        self.0.render(origin)
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.0.interactions(origin, out)
    }

    fn stacking(&self) -> Stacking {
        self.0.stacking()
    }

    fn into_children<'b>(mut self) -> Children<'b, Self, M>
    where
        Self: 'b,
    {
        match self.0.take_many() {
            Some(nodes) => Children::Many(nodes),
            None => Children::One(self),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M, V: Node<M> + ?Sized> crate::view::engine::ANode<M> for Box<V> {}
/// A boxed view is itself a view — including `Box<dyn View<M>>`, so views of
/// different shapes can be collected into one sequence.
impl<M, V: Node<M> + ?Sized> Node<M> for Box<V> {
    fn measure(&mut self, available: Size) {
        (**self).measure(available)
    }

    fn size(&self) -> Size {
        (**self).size()
    }

    fn render(&self, origin: Point) {
        (**self).render(origin)
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        (**self).interactions(origin, out)
    }

    fn stacking(&self) -> Stacking {
        (**self).stacking()
    }

    fn take_many<'a>(&mut self) -> Option<alloc::vec::Vec<Box<dyn Node<M> + 'a>>>
    where
        Self: 'a,
    {
        (**self).take_many()
    }
}

/// How a view treats whatever is already on the panel behind it.
///
/// Used by anything that paints over existing content — an overlay panel, a
/// dialog — so the choice reads the same wherever it appears.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Scrim {
    /// Left exactly as it was.
    #[default]
    None,
    /// Darkened, so the panel reads as the foreground.
    ///
    /// What is behind stays legible — roughly half its pixels survive.
    Dim,
}
