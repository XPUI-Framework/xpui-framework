//! Content that remembers the area its screen gave it.

use crate::geometry::{Point, Rect, Size};
use crate::view::{Interactions, Node};

/// Content that remembers the area it was given: offered and placed.
pub(in crate::screen::navigation) struct Probe<V>(V);

std::thread_local! {
    static PLACED: core::cell::Cell<Rect> = const { core::cell::Cell::new(Rect { origin: Point::ORIGIN, size: Size::ZERO }) };
}

/// `content`, remembering the area it is given.
pub(in crate::screen::navigation) fn probe<V>(content: V) -> Probe<V> {
    Probe(content)
}

/// The area the last probe drawn was given.
pub(in crate::screen::navigation) fn placed() -> Rect {
    PLACED.with(core::cell::Cell::get)
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Probe<V> {}
impl<V: Node<M>, M> Node<M> for Probe<V> {
    fn measure(&mut self, available: Size) {
        PLACED.with(|placed| {
            placed.set(Rect {
                origin: Point::ORIGIN,
                size: available,
            })
        });
        self.0.measure(available);
    }

    fn size(&self) -> Size {
        self.0.size()
    }

    fn render(&self, origin: Point) {
        PLACED.with(|placed| {
            placed.set(Rect {
                origin,
                size: placed.get().size,
            })
        });
        self.0.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.0.interactions(origin, out);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Probe<V> {}
impl<V: Node<M>, M> crate::view::Element<M> for Probe<V> {
    fn lower(self) -> impl Node<M> {
        self
    }
}
