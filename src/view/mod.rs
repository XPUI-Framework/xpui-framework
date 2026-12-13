//! The `View` trait: what stands in a tree, and how it lowers to a node.

mod either;
pub(crate) mod engine;
pub(crate) mod interaction;
pub(crate) mod mapped;
pub(crate) mod trigger;

pub use either::{Chosen, Either};

pub use interaction::InputMask;
pub(crate) use interaction::NO_FOCUS;
#[cfg(any(test, feature = "testing"))]
pub(crate) use interaction::Regions;
pub(crate) use interaction::appear;
pub(crate) use interaction::resume::Resume;
#[cfg(feature = "engine")]
pub use interaction::{Interaction, Interactions};
#[cfg(not(feature = "engine"))]
pub(crate) use interaction::{Interaction, Interactions};
pub use trigger::Reading;
#[cfg(not(feature = "engine"))]
pub(crate) use trigger::{Adjust, Trigger};
#[cfg(feature = "engine")]
pub use trigger::{Adjust, Trigger, value_at};

use alloc::boxed::Box;

pub(crate) use engine::Children;
pub(crate) use engine::primitive;
#[cfg(feature = "engine")]
pub use engine::{Node, Seal, Stacking};
#[cfg(not(feature = "engine"))]
pub(crate) use engine::{Node, Stacking};

use crate::geometry::{Point, Size};

/// A description of part of a screen: a built-in primitive, or a component
/// written as the composition of other views.
///
/// `impl View<M>` is SwiftUI's `some View`, generic over the message its
/// controls send. A component implements [`body`](View::body) alone, and
/// holds what it shows, never what it last measured:
///
/// ```
/// use xpui::{Text, View};
///
/// struct Battery {
///     percent: u8,
/// }
///
/// impl View<()> for Battery {
///     fn body(self) -> impl View<()> {
///         Text::new(if self.percent < 20 { "Low" } else { "Charged" })
///     }
/// }
/// ```
///
/// A view lowers to the [`Node`] the runtime paints: a primitive is its own,
/// a component its body's. Outside XPUI neither can be named, and a type of
/// an application's cannot be a view without a body:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0277")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// struct Gauge;
/// fn shown(_: impl xpui::View<()>) {}
/// shown(Gauge);
/// ```
///
/// nor reach the node its body lowers to, to measure it by hand:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0599")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// # xpui::testing::install();
/// let mut node = xpui::View::<()>::body(xpui::Text::new("Battery"));
/// node.measure(xpui::Size::new(480, 800));
/// ```
///
/// nor be a node besides a view, to be placed by hand:
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0433")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// struct Gauge;
/// impl xpui::View<()> for Gauge {
///     fn body(self) -> impl xpui::View<()> { xpui::Text::new("Battery") }
/// }
/// impl xpui::view::engine::Node<()> for Gauge {
///     fn measure(&mut self, _: xpui::Size) {}
///     fn size(&self) -> xpui::Size { xpui::Size::ZERO }
///     fn render(&self, _: xpui::Point) {}
/// }
/// ```
///
/// A component's body is made of other views, never of the component itself.
/// A body that returns `self` describes nothing: the impl compiles, but a
/// program that lowers it does not, with an overflow (E0275) that names no
/// line of yours.
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0275")]
#[cfg_attr(feature = "engine", doc = "```text")]
/// # xpui::testing::install();
/// struct Gauge;
/// impl xpui::View<()> for Gauge {
///     fn body(self) -> impl xpui::View<()> { self }
/// }
/// let _ = xpui::testing::lower(Gauge);
/// ```
#[diagnostic::on_unimplemented(message = "`{Self}` is not a view for messages of type `{M}`")]
#[diagnostic::on_unimplemented(note = "a type of yours stands in a tree as `impl View`")]
#[diagnostic::on_unimplemented(note = "an empty `body` returns `()`: return a view")]
pub trait View<M>: Sized {
    /// What this view is made of. Required: no default.
    fn body(self) -> impl View<M>;

    /// The node this view is drawn as: a component's is its body's.
    #[doc(hidden)]
    #[inline(always)]
    fn lower(self, _: engine::Seal) -> impl Node<M> {
        self.body().lower(engine::Seal)
    }
}

/// A view whose type is erased: views of different shapes in one sequence,
/// or a branch that returns one of two.
///
/// ```rust
/// # use xpui::testing::Node;
/// # use xpui::{AnyView, Divider, Modifiers, Size, Text, VStack};
/// # xpui::testing::install();
/// let rows: Vec<AnyView<()>> = vec![Text::new("Wi-Fi").boxed(), Divider::new().boxed()];
/// let mut list: VStack<()> = VStack::new(8).extend(rows);
/// list.measure(Size::new(480, 800));
/// assert!(list.size().height > 8, "both rows and the gap between them");
/// ```
pub struct AnyView<'a, M>(Box<dyn Node<M> + 'a>);

/// A boxed node is a view, so a tree built before lowering existed still
/// composes.
impl<'a, M> View<M> for Box<dyn Node<M> + 'a> {
    engine::primitive!(M);
}

impl<'a, M> From<Box<dyn Node<M> + 'a>> for AnyView<'a, M> {
    fn from(node: Box<dyn Node<M> + 'a>) -> Self {
        AnyView(node)
    }
}

impl<'a, M: 'a> View<M> for AnyView<'a, M> {
    engine::primitive!(M);
}

#[cfg(not(feature = "engine"))]
impl<'a, M: 'a> crate::view::engine::ANode<M> for AnyView<'a, M> {}
impl<'a, M: 'a> Node<M> for AnyView<'a, M> {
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

    fn into_box<'b>(self) -> Box<dyn Node<M> + 'b>
    where
        Self: 'b,
    {
        self.0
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
