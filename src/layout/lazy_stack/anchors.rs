//! Where each lazy stack's rows were last laid out, from one frame to the
//! next, while the screen's state stands.
//!
//! A tree is built again every frame and keeps nothing, so a stack would
//! measure every row above those in sight each frame to know where they
//! start. It keeps its first row in sight and where that row starts, its
//! height and its widest row instead: a frame then builds the rows it shows
//! and those it scrolls past, and no others.
//!
//! **Kept once for the app, a few stacks' worth**, as the focus anchor is:
//! only the screen on top takes input, and a place in each runtime would be
//! heap for every screen pushed. Every change of state may change the rows,
//! so each one ([`changed`]) makes every place kept stale, and the next frame
//! measures its rows again. A stack is known by its place among the lazy
//! stacks a layout meets, its rows and its width: see [`Key`].

/// How many stacks a screen keeps places for; a stack past them measures
/// every row on every frame.
const SLOTS: usize = 4;

/// What a stack is known by: how many lazy stacks the layout measured
/// before it, its rows and its width.
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub(crate) struct Key {
    pub(crate) order: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) width: i32,
}

/// One stack's place, as a frame left it.
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub(crate) struct Anchor {
    /// Which stack: its place among those measured, the first row's index
    /// and the one past the last, and the width it was laid out in.
    key: Key,
    /// The state it was measured in: see [`changed`].
    generation: u32,
    /// How many focus stops each row has.
    pub(crate) stops: usize,
    /// The whole stack's height and its widest row.
    pub(crate) height: i32,
    pub(crate) widest: i32,
    /// The first row in sight, counted from the stack's first, and where it
    /// starts, from the stack's top.
    pub(crate) first: usize,
    pub(crate) top: i32,
}

/// An anchor as the table keeps it: the key's four words, then the rest.
type Words<Word = usize> = [Word; 10];

impl Anchor {
    /// The stack `key` names, not yet measured.
    pub(crate) fn of(key: Key) -> Anchor {
        Anchor {
            key,
            ..Anchor::default()
        }
    }

    /// The place of the stack `key` names, if one was kept since the state
    /// last changed.
    pub(crate) fn find(key: Key) -> Option<Anchor> {
        let now = table::generation();
        Anchor::kept(key).filter(|kept| kept.generation == now)
    }

    /// The place of the stack `key` names as it was last kept, stale or not:
    /// where its rows were scrolled to, which a stack measuring them again
    /// starts looking from.
    pub(crate) fn kept(key: Key) -> Option<Anchor> {
        Anchor::slot(key).map(|slot| Anchor::from_words(table::load(slot)))
    }

    /// Keeps this place for the next frame: over the same stack's, else over
    /// one left from an earlier state, else over the last.
    pub(crate) fn keep(mut self) {
        let now = table::generation();
        self.generation = now;
        let slot = Anchor::slot(self.key)
            .or_else(|| (0..SLOTS).find(|&slot| table::load(slot)[4] != now as usize))
            .unwrap_or(SLOTS - 1);
        table::store(slot, self.words());
    }

    /// The slot that holds the stack `key` names.
    fn slot(key: Key) -> Option<usize> {
        let wanted = Anchor::of(key).words();
        (0..SLOTS).find(|&slot| table::load(slot)[..4] == wanted[..4])
    }

    fn words(&self) -> Words {
        [
            self.key.order,
            self.key.start,
            self.key.end,
            self.key.width as usize,
            self.generation as usize,
            self.stops,
            self.height as usize,
            self.widest as usize,
            self.first,
            self.top as usize,
        ]
    }

    fn from_words(words: Words) -> Anchor {
        let [
            order,
            start,
            end,
            width,
            generation,
            stops,
            height,
            widest,
            first,
            top,
        ] = words;
        Anchor {
            key: Key {
                order,
                start,
                end,
                width: width as i32,
            },
            generation: generation as u32,
            stops,
            height: height as i32,
            widest: widest as i32,
            first,
            top: top as i32,
        }
    }
}

/// A screen's layout starts: the next stack measured is its first.
pub(crate) fn begin_layout() {
    table::set_order(0);
}

/// The place of the stack being measured among those the layout met, and
/// one more for the next.
pub(crate) fn next_order() -> usize {
    let order = table::order();
    table::set_order(order + 1);
    order
}

/// The screen's state may have changed: every place kept is stale.
pub(crate) fn changed() {
    table::advance();
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod table {
    use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

    use super::{SLOTS, Words};

    /// Starts past every slot's 0, so no slot is current before one is kept.
    static GENERATION: AtomicU32 = AtomicU32::new(1);
    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static SLOT: [Words<AtomicUsize>; SLOTS] =
        [const { [const { AtomicUsize::new(0) }; 10] }; SLOTS];

    pub(super) fn generation() -> u32 {
        GENERATION.load(Ordering::Relaxed)
    }

    pub(super) fn order() -> usize {
        ORDER.load(Ordering::Relaxed)
    }

    pub(super) fn set_order(order: usize) {
        ORDER.store(order, Ordering::Relaxed);
    }

    pub(super) fn advance() {
        GENERATION.store(generation().wrapping_add(1).max(1), Ordering::Relaxed);
    }

    pub(super) fn load(slot: usize) -> Words {
        core::array::from_fn(|index| SLOT[slot][index].load(Ordering::Relaxed))
    }

    pub(super) fn store(slot: usize, words: Words) {
        for (kept, word) in SLOT[slot].iter().zip(words) {
            kept.store(word, Ordering::Relaxed);
        }
    }
}

/// **Thread-local under test**, as the focus anchor is: a test binary runs
/// its cases in parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod table {
    use core::cell::Cell;

    use super::{SLOTS, Words};

    thread_local! {
        static GENERATION: Cell<u32> = const { Cell::new(1) };
        static ORDER: Cell<usize> = const { Cell::new(0) };
        static SLOT: Cell<[Words; SLOTS]> = const { Cell::new([[0; 10]; SLOTS]) };
    }

    pub(super) fn generation() -> u32 {
        GENERATION.with(Cell::get)
    }

    pub(super) fn order() -> usize {
        ORDER.with(Cell::get)
    }

    pub(super) fn set_order(order: usize) {
        ORDER.with(|kept| kept.set(order));
    }

    pub(super) fn advance() {
        GENERATION.with(|kept| kept.set(kept.get().wrapping_add(1).max(1)));
    }

    pub(super) fn load(slot: usize) -> Words {
        SLOT.with(|kept| kept.get()[slot])
    }

    pub(super) fn store(slot: usize, words: Words) {
        SLOT.with(|kept| {
            let mut all = kept.get();
            all[slot] = words;
            kept.set(all);
        });
    }
}
