//! A component's messages translated into its parent's, and the other
//! chainable helpers every element has.

use alloc::boxed::Box;

use super::{AnyElement, Children, Element, Interactions, Node, Stacking};
use crate::geometry::{Point, Size};

/// A component's view, with its messages translated into its parent's.
///
/// Built by [`ViewExt::map`].
pub struct Mapped<V, N, M, F = fn(N) -> M> {
    inner: V,
    convert: F,
    message: core::marker::PhantomData<fn(N) -> M>,
}

#[cfg(not(feature = "engine"))]
impl<V, N, M, F> crate::view::engine::ANode<M> for Mapped<V, N, M, F>
where
    V: Node<N>,
    F: Fn(N) -> M + Copy + 'static,
    N: 'static,
    M: 'static,
{
}
impl<V, N, M, F> Node<M> for Mapped<V, N, M, F>
where
    V: Node<N>,
    F: Fn(N) -> M + Copy + 'static,
    N: 'static,
    M: 'static,
{
    fn measure(&mut self, available: Size) {
        self.inner.measure(available)
    }

    fn size(&self) -> Size {
        self.inner.size()
    }

    fn render(&self, origin: Point) {
        self.inner.render(origin)
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let mut inner = out.child();
        self.inner.interactions(origin, &mut inner);
        out.absorb(inner, self.convert);
    }

    fn stacking(&self) -> Stacking {
        self.inner.stacking()
    }

    fn into_children<'a>(self) -> Children<'a, Self, M>
    where
        Self: 'a,
    {
        let convert = self.convert;
        match self.inner.into_children() {
            Children::One(inner) => Children::One(Mapped {
                inner,
                convert,
                message: core::marker::PhantomData,
            }),
            Children::Many(nodes) => Children::Many(
                nodes
                    .into_iter()
                    .map(|inner| {
                        Box::new(Mapped {
                            inner,
                            convert,
                            message: core::marker::PhantomData,
                        }) as Box<dyn Node<M> + 'a>
                    })
                    .collect(),
            ),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V, N, M, F> crate::view::engine::AnElement<M> for Mapped<V, N, M, F>
where
    V: Node<N>,
    F: Fn(N) -> M + Copy + 'static,
    N: 'static,
    M: 'static,
{
}
impl<V, N, M, F> Element<M> for Mapped<V, N, M, F>
where
    V: Node<N>,
    F: Fn(N) -> M + Copy + 'static,
    N: 'static,
    M: 'static,
{
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

/// Chainable helpers available on every view.
pub trait ViewExt<M>: Element<M> {
    /// Erase this view's type, for collecting views of different shapes.
    fn boxed<'a>(self) -> AnyElement<'a, M>
    where
        Self: 'a,
        M: 'a,
    {
        AnyElement(Box::new(self.lower()))
    }

    /// Translate this view's messages into another type.
    ///
    /// This is what lets a component own its state and its own message enum
    /// while still composing into a screen:
    ///
    /// ```rust
    /// # use xpui::{Modifiers, Text, VStack, Element, ViewExt, vstack};
    /// # #[derive(Clone, Copy)]
    /// # enum UnitMsg { Cycle }
    /// # #[derive(Clone, Copy)]
    /// # enum Msg { Units(UnitMsg) }
    /// # struct Units;
    /// # impl Units {
    /// #     fn view(&self, _bytes: i32) -> impl Element<UnitMsg> + use<> {
    /// #         Text::new("1 KiB").on_tap(UnitMsg::Cycle)
    /// #     }
    /// # }
    /// # xpui::testing::install();
    /// # let (units, free) = (Units, 1024);
    /// # let _: VStack<Msg> =
    /// vstack![8; units.view(free).map(Msg::Units)]
    /// # ;
    /// ```
    fn map<P>(self, convert: fn(M) -> P) -> Mapped<impl Node<M>, M, P> {
        Mapped {
            inner: self.lower(),
            convert,
            message: core::marker::PhantomData,
        }
    }

    /// Translate this view's messages into another type, handing `context`
    /// along: the row a component stands for, so each row's messages say
    /// which.
    ///
    /// ```rust
    /// # use xpui::{Modifiers, Text, VStack, ViewExt, vstack};
    /// #[derive(Clone, Copy)]
    /// enum RowMsg { Open, Delete }
    /// #[derive(Clone, Copy)]
    /// enum Msg { Row(usize, RowMsg) }
    ///
    /// # xpui::testing::install();
    /// let row = |index: usize| Text::new("Emma").on_tap(RowMsg::Open).map_with(index, Msg::Row);
    /// let list: VStack<Msg> = vstack![8; row(0), row(1)];
    /// # let _ = RowMsg::Delete;
    /// ```
    fn map_with<C, P>(
        self,
        context: C,
        convert: fn(C, M) -> P,
    ) -> Mapped<impl Node<M>, M, P, impl Fn(M) -> P + Copy + 'static>
    where
        C: Copy + 'static,
        M: 'static,
        P: 'static,
    {
        Mapped {
            inner: self.lower(),
            convert: move |message| convert(context, message),
            message: core::marker::PhantomData,
        }
    }
}

impl<M, E: Element<M>> ViewExt<M> for E {}
