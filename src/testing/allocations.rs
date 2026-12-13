//! Counting what reaches the heap: what a screen builds in `update` it keeps,
//! and what `body()` builds it pays for on every frame — see
//! [`Text`](crate::Text). This is the part a test can hold.
//!
//! **`cfg(test)`, not the `testing` feature.** A `#[global_allocator]` belongs
//! to a whole binary, and this crate's `testing` feature is a dev-dependency of
//! the backends, the gallery and the tutorial — enabling it must not quietly
//! replace the allocator in every one of their test binaries. This one is
//! compiled only into `xpui`'s own.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::Cell;

/// Counts allocations on the calling thread.
///
/// Thread-local rather than one shared count because this binary runs its cases
/// in parallel: a global counter would measure whatever else happened to be
/// building a view tree at the time, and the failure would come and go.
struct Counting;

thread_local! {
    /// `const` initialiser, so first touch cannot itself allocate and recurse
    /// into the allocator doing the asking. `Cell<usize>` has no destructor, so
    /// nothing is registered for TLS teardown either.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    /// Bytes allocated on this thread and not yet freed here. Signed: a block
    /// another thread allocated may be freed on this one.
    static LIVE: Cell<isize> = const { Cell::new(0) };
    /// The most [`LIVE`] has been since [`peak_bytes`] last started counting.
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

/// Moves this thread's live count by `bytes`, quietly during TLS teardown.
fn live_by(bytes: isize) {
    let _ = LIVE.try_with(|live| {
        live.set(live.get() + bytes);
        let _ = PEAK.try_with(|peak| peak.set(peak.get().max(live.get())));
    });
}

/// The allocation's size as a count of bytes; a layout's size always fits.
fn signed(layout: Layout) -> isize {
    isize::try_from(layout.size()).unwrap_or(isize::MAX)
}

// Safety: every call is forwarded to `System` with its layout untouched, so
// the contract `System` keeps is the one this keeps.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // `try_with`, because a `Cell` touched during TLS teardown panics — and
        // unwinding out of an allocator is **undefined behaviour**, not a
        // failed test.
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        live_by(signed(layout));
        // Safety: `layout` is forwarded untouched, under the contract the call
        // arrived with; an altered one would be undefined behaviour.
        unsafe { std::alloc::System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        live_by(-signed(layout));
        // Safety: `ptr` and `layout` are the pair `alloc` returned, forwarded
        // unchanged; any other pair is undefined behaviour.
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// How many allocations `body` made on this thread.
pub(crate) fn allocations(body: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

/// Bytes this thread has allocated and not freed: what it holds on the heap
/// now, measured against an earlier reading.
pub(crate) fn live_bytes() -> isize {
    LIVE.with(Cell::get)
}

/// The most bytes `body` held on this thread at once, over what was held
/// when it started: the heap a device would need for it.
pub(crate) fn peak_bytes(body: impl FnOnce()) -> isize {
    let start = live_bytes();
    let outer = PEAK.with(|peak| peak.replace(start));
    body();
    let reached = PEAK.with(|peak| peak.replace(outer.max(peak.get())));
    reached - start
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    /// The meter has to move, or "allocated nothing" is true of everything.
    #[test]
    fn the_counter_notices_an_allocation() {
        let counted = allocations(|| assert_eq!(String::from("abc").len(), 3));
        assert!(counted > 0, "a String must register, or the meter is dead");
    }

    /// The peak is what was held at once, not what was held in all.
    #[test]
    fn the_peak_is_the_most_held_at_once() {
        let peak = peak_bytes(|| {
            drop(String::with_capacity(100));
            drop(String::with_capacity(100));
        });
        assert!((100..200).contains(&peak), "one block at a time: {peak}");
    }

    /// A block held counts while it is held, and not after it is freed.
    #[test]
    fn live_bytes_follow_a_block() {
        let before = live_bytes();
        let held = String::from("abcdefgh");
        assert!(live_bytes() - before >= 8, "eight bytes are held");
        drop(held);
        assert_eq!(live_bytes(), before, "and given back");
    }
}
