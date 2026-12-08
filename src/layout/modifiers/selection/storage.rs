//! Where the style in force is kept: two words, so a plain atomic holds it
//! on a device without locks or `unsafe`.
//!
//! The first word says whether a style is set, its shape, fill and stroke;
//! the second its four offsets. Both stay 0, "no style", in an app that sets
//! none.

use crate::geometry::Insets;
use crate::host::{Ink, Shape};

use super::SelectionStyle;

/// The first word's bit for "a style is set".
const SET: u32 = 1;

/// The two words for `style`, or zeros for none.
fn pack(style: Option<SelectionStyle>) -> [u32; 2] {
    let Some(style) = style else {
        return [0, 0];
    };
    let (shape, radius) = match style.shape {
        None => (0, 0),
        Some(Shape::Rect) => (1, 0),
        Some(Shape::Rounded(radius)) => (2, radius.clamp(0, 0xFFFF) as u32),
        Some(Shape::Capsule) => (3, 0),
        Some(Shape::Circle) => (4, 0),
    };
    let ink = |ink: Ink| match ink {
        Ink::Black => 1,
        Ink::White => 2,
        Ink::Grey => 3,
    };
    let fill = style.fill.map_or(0, ink);
    let (width, stroke) = style.stroke;
    let first = SET
        | (shape << 1)
        | (fill << 4)
        | (ink(stroke) << 6)
        | ((width.clamp(0, 0xFF) as u32) << 8)
        | (radius << 16);
    // An offset past 7 is drawn as 7, so nothing is lost at 8 bits.
    let side = |offset: i32, shift: u32| (offset.clamp(-128, 7) as i8 as u8 as u32) << shift;
    let offset = style.offset;
    let second = side(offset.top, 0)
        | side(offset.right, 8)
        | side(offset.bottom, 16)
        | side(offset.left, 24);
    [first, second]
}

/// The style the two words hold, if one is set.
fn unpack([first, second]: [u32; 2]) -> Option<SelectionStyle> {
    if first & SET == 0 {
        return None;
    }
    let ink = |bits: u32| match bits & 3 {
        2 => Ink::White,
        3 => Ink::Grey,
        _ => Ink::Black,
    };
    let shape = match (first >> 1) & 7 {
        1 => Some(Shape::Rect),
        2 => Some(Shape::Rounded((first >> 16) as i32)),
        3 => Some(Shape::Capsule),
        4 => Some(Shape::Circle),
        _ => None,
    };
    let fill = ((first >> 4) & 3 != 0).then(|| ink(first >> 4));
    let side = |shift: u32| (second >> shift) as u8 as i8 as i32;
    Some(SelectionStyle {
        shape,
        fill,
        stroke: (((first >> 8) & 0xFF) as i32, ink(first >> 6)),
        offset: Insets {
            top: side(0),
            right: side(8),
            bottom: side(16),
            left: side(24),
        },
    })
}

/// Makes `style` the one in force.
pub(super) fn set(style: Option<SelectionStyle>) {
    words::set(pack(style));
}

/// The style in force, if one is set.
pub(super) fn get() -> Option<SelectionStyle> {
    unpack(words::get())
}

/// Two atomics on a device, which has one thread and one panel: written
/// only by the setters, so an app that calls none carries a constant 0.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod words {
    use core::sync::atomic::{AtomicU32, Ordering};

    static FIRST: AtomicU32 = AtomicU32::new(0);
    static SECOND: AtomicU32 = AtomicU32::new(0);

    pub(super) fn set([first, second]: [u32; 2]) {
        FIRST.store(first, Ordering::Relaxed);
        SECOND.store(second, Ordering::Relaxed);
    }

    pub(super) fn get() -> [u32; 2] {
        [
            FIRST.load(Ordering::Relaxed),
            SECOND.load(Ordering::Relaxed),
        ]
    }
}

/// **Thread-local under test**, as the value mode is: a test binary runs its
/// cases in parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod words {
    use core::cell::Cell;

    thread_local! {
        static WORDS: Cell<[u32; 2]> = const { Cell::new([0, 0]) };
    }

    pub(super) fn set(words: [u32; 2]) {
        WORDS.with(|cell| cell.set(words));
    }

    pub(super) fn get() -> [u32; 2] {
        WORDS.with(Cell::get)
    }
}
