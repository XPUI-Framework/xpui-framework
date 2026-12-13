//! A report's words, kept off the heap: a test build runs in the heap the
//! shipped one is sized for, so what it adds to report a screen must not
//! take that heap.
//!
//! The words go into a fixed pool, one run after another, and the pool
//! starts over once no report holds a run in it: a tree is built, painted
//! and dropped whole, so it empties after each frame. Words too long for one
//! run, or past the pool's room, go to the heap.

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

/// The pool's bytes: a screen's reports, with room to spare. Static memory
/// of the test build only, which has room for it.
const ROOM: usize = 4096;

/// The longest run kept in the pool: a report is copied onto the stack to be
/// sent, so this is what sending one adds to the stack.
const LONGEST: usize = 160;

/// A report's words, where they are kept: two words, as a reported view
/// carries one of these.
pub(super) enum Words {
    /// The pool's bytes from `start`, `len` of them: none when `len` is 0,
    /// and then nothing of the pool is held.
    Pooled { start: u16, len: u16 },
    /// On the heap: too long for the pool, or no room left in it.
    Held(alloc::boxed::Box<str>),
}

impl Words {
    /// No words.
    pub(super) const EMPTY: Words = Words::Pooled { start: 0, len: 0 };

    /// Appends `text`, each `\0` of it made a space.
    pub(super) fn push(&mut self, text: &str) {
        self.append(text, true);
    }

    /// Appends a `\0`, the separator between a report's parts.
    pub(super) fn separate(&mut self) {
        self.append("\0", false);
    }

    /// Appends `text`, its `\0`s made spaces if `spacing`.
    fn append(&mut self, text: &str, spacing: bool) {
        if text.is_empty() {
            return;
        }
        let run = (text.as_bytes(), spacing);
        let grown = match self {
            Words::Pooled { len: 0, .. } => with(|pool| pool.take(run)),
            Words::Pooled { start, len } => {
                // Moved in place: a run replaced would be released.
                if let Some(moved) = with(|pool| pool.grow(*start, *len, run)) {
                    (*start, *len) = moved;
                    return;
                }
                None
            }
            Words::Held(_) => None,
        };
        match grown {
            Some((start, len)) => *self = Words::Pooled { start, len },
            None => {
                let mut held = alloc::string::String::new();
                self.read(|old| {
                    held.reserve_exact(old.len() + text.len());
                    held.push_str(old);
                });
                push_spaced(&mut held, text, spacing);
                *self = Words::Held(held.into_boxed_str());
            }
        }
    }

    /// Whether no words were given.
    pub(super) fn is_empty(&self) -> bool {
        matches!(self, Words::Pooled { len: 0, .. })
    }

    /// Calls `read` with the words.
    pub(super) fn read<R>(&self, read: impl FnOnce(&str) -> R) -> R {
        match self {
            Words::Held(text) => read(text),
            Words::Pooled { start, len } => {
                let mut copy = [0u8; LONGEST];
                let (start, len) = (usize::from(*start), usize::from(*len));
                let into = copy.get_mut(..len).unwrap_or_default();
                with(|pool| pool.copy(start, into));
                read(core::str::from_utf8(into).unwrap_or(""))
            }
        }
    }
}

impl Drop for Words {
    fn drop(&mut self) {
        if matches!(self, Words::Pooled { len: 1.., .. }) {
            with(Pool::release);
        }
    }
}

/// A `\0` as a space: a report's own separator is not a word's.
fn spaced(byte: u8) -> u8 {
    if byte == 0 { b' ' } else { byte }
}

/// Appends `text` to `held`, its `\0`s made spaces if `spacing`, growing it
/// by no more than that.
fn push_spaced(held: &mut alloc::string::String, text: &str, spacing: bool) {
    if !spacing {
        held.push_str(text);
        return;
    }
    for (index, part) in text.split('\0').enumerate() {
        if index > 0 {
            held.push(' ');
        }
        held.push_str(part);
    }
}

/// Bytes to append to a run, and whether their `\0`s become spaces.
type Run<'t> = (&'t [u8], bool);

/// Runs of words, one after another, emptied when none is held.
pub(super) struct Pool {
    bytes: [AtomicU8; ROOM],
    /// Where the next run starts.
    top: AtomicUsize,
    /// How many runs are held.
    held: AtomicUsize,
}

impl Pool {
    pub(super) const fn new() -> Self {
        Pool {
            bytes: [const { AtomicU8::new(0) }; ROOM],
            top: AtomicUsize::new(0),
            held: AtomicUsize::new(0),
        }
    }

    /// A new run of `bytes`: its start and length, or `None` with no room.
    pub(super) fn take(&self, bytes: Run<'_>) -> Option<(u16, u16)> {
        let start = self.top.load(Ordering::Relaxed);
        let run = self.put(start, 0, bytes)?;
        self.held
            .store(self.held.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
        Some(run)
    }

    /// The run at `start`, `len` long, with `bytes` after it: in place on
    /// the top run, else copied to the top first. `None` with no room; the
    /// run is then still held, for its words to be read.
    pub(super) fn grow(&self, start: u16, len: u16, bytes: Run<'_>) -> Option<(u16, u16)> {
        let (from, old) = (usize::from(start), usize::from(len));
        let top = self.top.load(Ordering::Relaxed);
        if from + old == top {
            return self.put(from, old, bytes);
        }
        let new = bytes.0.len();
        if old + new > LONGEST || top + old + new > ROOM {
            return None;
        }
        for offset in 0..old {
            let byte = self.bytes[from + offset].load(Ordering::Relaxed);
            self.bytes[top + offset].store(byte, Ordering::Relaxed);
        }
        self.top.store(top + old, Ordering::Relaxed);
        self.put(top, old, bytes)
    }

    /// Writes `bytes` after the `len` at `start`, which ends at the top.
    fn put(&self, start: usize, len: usize, (bytes, spacing): Run<'_>) -> Option<(u16, u16)> {
        let end = start + len + bytes.len();
        if end > ROOM || len + bytes.len() > LONGEST {
            return None;
        }
        for (slot, &byte) in self.bytes[start + len..end].iter().zip(bytes) {
            slot.store(if spacing { spaced(byte) } else { byte }, Ordering::Relaxed);
        }
        self.top.store(end, Ordering::Relaxed);
        Some((u16::try_from(start).ok()?, u16::try_from(end - start).ok()?))
    }

    /// Copies the bytes from `start` into `into`.
    pub(super) fn copy(&self, start: usize, into: &mut [u8]) {
        for (offset, slot) in into.iter_mut().enumerate() {
            *slot = self.bytes[start + offset].load(Ordering::Relaxed);
        }
    }

    /// One run is no longer held; with none held, the pool starts over.
    pub(super) fn release(&self) {
        let held = self.held.load(Ordering::Relaxed).saturating_sub(1);
        self.held.store(held, Ordering::Relaxed);
        if held == 0 {
            self.top.store(0, Ordering::Relaxed);
        }
    }

    /// How many bytes the pool hands out from now.
    #[cfg(test)]
    pub(super) fn top(&self) -> usize {
        self.top.load(Ordering::Relaxed)
    }
}

/// The pool, on a device: one thread, load and store only.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
pub(super) fn with<R>(run: impl FnOnce(&Pool) -> R) -> R {
    static POOL: Pool = Pool::new();
    run(&POOL)
}

/// **Thread-local under test**, as the clip stack is: cases run on parallel
/// threads, and one case's reports would empty another's pool.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
pub(super) fn with<R>(run: impl FnOnce(&Pool) -> R) -> R {
    thread_local! {
        static POOL: Pool = const { Pool::new() };
    }
    POOL.with(run)
}
