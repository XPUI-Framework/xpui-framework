//! A component's messages translated into its parent's, and the other
//! chainable helpers every view has.

use alloc::boxed::Box;

use super::engine::Seal;
use super::{AnyView, Children, Interactions, Node, Stacking, View};
use crate::geometry::{Point, Size};

/// A component's view, with its messages translated into its parent's.
///
/// Built by [`Modifiers::map`](crate::Modifiers::map).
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

impl<V, N, M, F> View<M> for Mapped<V, N, M, F>
where
    V: Node<N>,
    F: Fn(N) -> M + Copy + 'static,
    N: 'static,
    M: 'static,
{
    crate::view::primitive!(M);
}

/// [`Modifiers::boxed`](crate::Modifiers::boxed)'s body.
#[inline(always)]
pub(crate) fn boxed<'a, M, V: View<M> + 'a>(view: V) -> AnyView<'a, M>
where
    M: 'a,
{
    AnyView(Node::into_box(view.lower(Seal)))
}

/// [`Modifiers::map`](crate::Modifiers::map)'s body.
#[inline(always)]
pub(crate) fn map<M, P, V: View<M>>(view: V, convert: fn(M) -> P) -> Mapped<impl Node<M>, M, P> {
    Mapped {
        inner: view.lower(Seal),
        convert,
        message: core::marker::PhantomData,
    }
}

/// [`Modifiers::map_with`](crate::Modifiers::map_with)'s body.
#[inline(always)]
pub(crate) fn map_with<M, C, P, V: View<M>>(
    view: V,
    context: C,
    convert: fn(C, M) -> P,
) -> Mapped<impl Node<M>, M, P, impl Fn(M) -> P + Copy + 'static>
where
    C: Copy + 'static,
    M: 'static,
    P: 'static,
{
    Mapped {
        inner: view.lower(Seal),
        convert: move |message| convert(context, message),
        message: core::marker::PhantomData,
    }
}
