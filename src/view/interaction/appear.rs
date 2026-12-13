//! Views that send a message as they come into sight: see
//! [`on_appear`](crate::Modifiers::on_appear).
//!
//! A view is known by a key: inside a [`LazyVStack`](crate::LazyVStack), its
//! stack and its row; anywhere else, its place among the views outside one
//! that ask, in the order a walk meets them. The keys the last paint showed
//! are kept for the app, as the lazy stacks' places are: a view arrives
//! when a paint shows its key and the one before did not. The paint only
//! notes that one did; the next frame, after the panel shows it, builds the
//! tree and sends the first arrival's message, so a message that blocks (a
//! page fetched) runs with the paint that brought it on the panel. One a
//! frame: the others are left out of what was seen, and arrive at the next.

use alloc::boxed::Box;

use super::Interactions;
use crate::geometry::{Point, Rect, Size};
use crate::view::{Node, Stacking, View};

/// How many keys a paint keeps: views past them that ask arrive on every
/// paint.
const SEEN: usize = 8;
/// A key's top bit: the view is outside a lazy stack.
const OUTSIDE: u32 = 1 << 31;

/// What one walk met of the views that ask.
pub(crate) struct Appeared<M> {
    /// The keys met, up to [`SEEN`]: those seen before, and the arrival
    /// whose message is `pending`.
    now: [u32; SEEN],
    count: usize,
    /// How many outside a lazy stack were met: the next one's place.
    outside: u32,
    /// The first arrival's message, and its key.
    pending: Option<M>,
    arrival: u32,
    /// An arrival was met past the first: another paint has one.
    more: bool,
}

impl<M> Interactions<M> {
    /// A view at `rect` that sends `message` as it comes into sight is in
    /// this walk. A lazy stack's row is in sight, as it is built only then;
    /// one outside a lazy stack is when it meets the scroll view's viewport,
    /// or when no scroll view holds it. One out of sight keeps its place
    /// among those outside, so the views after it keep their keys, and stays
    /// seen if it was; one not seen yet waits to be in sight.
    pub(crate) fn appear(&mut self, message: M, rect: Rect) {
        if self.ignoring {
            return;
        }
        let row = table::row();
        let sight = row != 0
            || self
                .viewport()
                .is_none_or(|(view, _)| view.intersects(rect));
        let appeared = self.appeared();
        let key = match row {
            0 => {
                appeared.outside += 1;
                OUTSIDE | appeared.outside
            }
            row => row,
        };
        let seen = table::seen(key);
        if !seen && (!sight || appeared.pending.is_some()) {
            appeared.more |= sight;
            return;
        }
        if let Some(slot) = appeared.now.get_mut(appeared.count) {
            *slot = key;
            appeared.count += 1;
        }
        if !seen {
            appeared.pending = Some(message);
            appeared.arrival = key;
        }
    }

    /// A sub-component's views that ask, as this walk's: their places
    /// outside a lazy stack after the ones met so far, their message
    /// translated by `convert`.
    pub(crate) fn absorb_appeared<N>(&mut self, inner: Appeared<N>, convert: impl Fn(N) -> M) {
        let appeared = self.appeared();
        let offset = appeared.outside;
        appeared.outside += inner.outside;
        let shift = |key: u32| match key & OUTSIDE {
            0 => key,
            _ => key + offset,
        };
        // Its arrival is this walk's, unless this one met one first: then
        // it is left out of what was seen, and arrives at the next paint.
        let adopted = appeared.pending.is_none();
        let declined = !adopted && inner.pending.is_some();
        appeared.more |= inner.more || declined;
        if let Some(message) = inner.pending.filter(|_| adopted) {
            appeared.pending = Some(convert(message));
            appeared.arrival = shift(inner.arrival);
        }
        for &key in &inner.now[..inner.count] {
            let left_out = declined && key == inner.arrival;
            if let Some(slot) = appeared.now.get_mut(appeared.count).filter(|_| !left_out) {
                *slot = shift(key);
                appeared.count += 1;
            }
        }
    }

    /// What this walk met, made when the first view asks.
    fn appeared(&mut self) -> &mut Appeared<M> {
        self.appeared.get_or_insert_with(|| {
            Box::new(Appeared {
                now: [0; SEEN],
                count: 0,
                outside: 0,
                pending: None,
                arrival: 0,
                more: false,
            })
        })
    }

    /// The first view this walk met that the last paint did not show:
    /// what it sends. What the walk met is kept as seen.
    pub(crate) fn take_arrival(&mut self) -> Option<M> {
        let appeared = self.appeared.as_mut()?;
        table::keep(&appeared.now[..appeared.count]);
        appeared.pending.take()
    }

    /// Says what a paint of this tree showed: an arrival waits for the next
    /// frame; with none, what it showed is what was seen.
    pub(crate) fn painted_arrivals(&self) {
        match &self.appeared {
            Some(appeared) if appeared.pending.is_some() || appeared.more => table::arrive(),
            Some(appeared) => table::keep(&appeared.now[..appeared.count]),
            None => table::keep(&[]),
        }
    }
}

/// Whether a paint showed a view arriving, since the last frame asked:
/// asked once, then false until another paint shows one.
pub(crate) fn arrived() -> bool {
    table::take_arrived()
}

/// A lazy stack walks row `row` of the stack `order` (its place among the
/// stacks measured): a view that asks inside it is known by these.
pub(crate) fn enter_row(order: usize, row: usize) {
    let order = u32::try_from(order & 0x7f).unwrap_or(0);
    let row = u32::try_from(row & 0x00ff_ffff).unwrap_or(0);
    table::set_row(1 + (order << 24 | row));
}

/// The lazy stack's row is walked.
pub(crate) fn leave_row() {
    table::set_row(0);
}

/// A view that sends a message as it comes into sight: built by
/// [`on_appear`](crate::Modifiers::on_appear). It draws, sizes and declares
/// as its child, and tells the walk it is there.
pub(crate) struct Appear<V, M> {
    child: V,
    message: Option<M>,
}

impl<V, M> Appear<V, M> {
    /// `child`, sending `message` as it comes into sight.
    pub(crate) fn new(child: V, message: M) -> Self {
        Appear {
            child,
            message: Some(message),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Appear<V, M> {}
impl<V: Node<M>, M> Node<M> for Appear<V, M> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(message) = self.message.take() {
            let size = self.child.size();
            out.appear(message, Rect { origin, size });
        }
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for Appear<V, M> {
    crate::view::primitive!(M);
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod table {
    use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

    use super::SEEN;

    static ROW: AtomicU32 = AtomicU32::new(0);
    static ARRIVED: AtomicBool = AtomicBool::new(false);
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    static SEEN_KEYS: [AtomicU32; SEEN] = [const { AtomicU32::new(0) }; SEEN];

    pub(super) fn row() -> u32 {
        ROW.load(Ordering::Relaxed)
    }

    pub(super) fn set_row(row: u32) {
        ROW.store(row, Ordering::Relaxed);
    }

    pub(super) fn seen(key: u32) -> bool {
        let count = COUNT.load(Ordering::Relaxed);
        SEEN_KEYS[..count]
            .iter()
            .any(|kept| kept.load(Ordering::Relaxed) == key)
    }

    pub(super) fn keep(keys: &[u32]) {
        for (kept, &key) in SEEN_KEYS.iter().zip(keys) {
            kept.store(key, Ordering::Relaxed);
        }
        COUNT.store(keys.len().min(SEEN), Ordering::Relaxed);
    }

    pub(super) fn arrive() {
        ARRIVED.store(true, Ordering::Relaxed);
    }

    /// Load and store, not a swap: a board's core has no atomic
    /// read-modify-write, and one thread.
    pub(super) fn take_arrived() -> bool {
        let arrived = ARRIVED.load(Ordering::Relaxed);
        ARRIVED.store(false, Ordering::Relaxed);
        arrived
    }
}

/// **Thread-local under test**, as the lazy stacks' places are: a test
/// binary runs its cases in parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod table {
    use core::cell::Cell;

    use super::SEEN;

    thread_local! {
        static ROW: Cell<u32> = const { Cell::new(0) };
        static ARRIVED: Cell<bool> = const { Cell::new(false) };
        static SEEN_KEYS: Cell<([u32; SEEN], usize)> = const { Cell::new(([0; SEEN], 0)) };
    }

    pub(super) fn row() -> u32 {
        ROW.with(Cell::get)
    }

    pub(super) fn set_row(row: u32) {
        ROW.with(|kept| kept.set(row));
    }

    pub(super) fn seen(key: u32) -> bool {
        SEEN_KEYS.with(|kept| {
            let (keys, count) = kept.get();
            keys[..count].contains(&key)
        })
    }

    pub(super) fn keep(keys: &[u32]) {
        let mut all = [0; SEEN];
        let count = keys.len().min(SEEN);
        all[..count].copy_from_slice(&keys[..count]);
        SEEN_KEYS.with(|kept| kept.set((all, count)));
    }

    pub(super) fn arrive() {
        ARRIVED.with(|kept| kept.set(true));
    }

    pub(super) fn take_arrived() -> bool {
        ARRIVED.with(|kept| kept.replace(false))
    }
}
