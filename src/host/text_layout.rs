//! Fitting text to a width: the longest prefix that fits, a line cut with an
//! ellipsis, and the next line of a word-wrapped run.
//!
//! Nothing here stores a line. A wrapped paragraph is walked from its start
//! each time it is measured or drawn, so wrapping costs no allocation, only
//! a few width probes per line.

use super::{Font, Ink, Renderer, Surface};
use crate::geometry::Point;

/// What a line cut short ends with.
pub const ELLIPSIS: &str = "…";

/// The longest prefix of `text` no wider than `width` in `font`: its length
/// in bytes, and its width.
///
/// Found by halving rather than by walking: each probe is a `text_width`,
/// which on a backend across an FFI boundary is a call into C++. Offsets stay
/// on char boundaries, so the prefix is always a valid `&str`.
pub fn fit(text: &str, font: Font, width: i32) -> (usize, i32) {
    let whole = font.text_width(text);
    if whole <= width {
        return (text.len(), whole);
    }
    let (mut low, mut fitted, mut high) = (0, 0, text.len());
    while low < high {
        // Biased upward, so the loop cannot stall on `low == high - 1`.
        let mut mid = low + (high - low).div_ceil(2);
        while !text.is_char_boundary(mid) {
            mid += 1;
        }
        let measured = font.text_width(head(text, mid));
        if measured <= width {
            low = mid;
            fitted = measured;
        } else {
            high = mid - 1;
            while !text.is_char_boundary(high) {
                high -= 1;
            }
        }
    }
    (low, fitted)
}

/// Draws `text` on `canvas`, on one line within `width`, cutting whole
/// characters and ending with an ellipsis when it does not fit.
///
/// When not even the ellipsis fits, it draws nothing: a partial glyph reads
/// as a rendering fault. For a backend's chrome, which paints on its own
/// canvas; a component's text is a [`Text`](crate::Text).
pub fn draw_truncated<C: Surface + ?Sized>(
    canvas: &C,
    origin: Point,
    text: &str,
    font: Font,
    width: i32,
    ink: Ink,
) {
    cut_with(origin, text, font, width, false, &mut |at, run| match ink {
        Ink::Black => canvas.draw_text(at, run, font.id(), font.style()),
        _ => canvas.draw_text_ink(at, run, font.id(), font.style(), ink),
    });
}

impl Renderer {
    drawing! {
        /// [`draw_truncated`] on the installed host, for a primitive: XPUI's
        /// own, and with `engine` one written outside it.
        fn draw_truncated(origin: Point, text: &str, font: Font, width: i32, ink: Ink) {
            cut(origin, text, font, width, ink, false);
        }
    }
}

/// [`Renderer::draw_truncated`], and with `more` the ellipsis is drawn even when `text`
/// fits, because more text follows that will not be shown.
pub(crate) fn cut(origin: Point, text: &str, font: Font, width: i32, ink: Ink, more: bool) {
    cut_with(origin, text, font, width, more, &mut |at, run| {
        draw(at, run, font, ink)
    });
}

/// Where the runs of a cut `text` go: `put` is handed each run and its
/// origin, the text and then the ellipsis. A `dyn`, so a backend's chrome
/// and XPUI's own text share one copy of the cut.
fn cut_with(
    origin: Point,
    text: &str,
    font: Font,
    width: i32,
    more: bool,
    put: &mut dyn FnMut(Point, &str),
) {
    if width <= 0 || !font.is_available() {
        return;
    }
    if !more && font.text_width(text) <= width {
        return put(origin, text);
    }
    let room = width - font.text_width(ELLIPSIS);
    if room < 0 {
        return;
    }
    // Two runs, not one joined string: joining would allocate on every paint.
    let (end, fitted) = fit(text, font, room);
    let prefix = trim_spaces(head(text, end));
    let fitted = if prefix.len() == end {
        fitted
    } else {
        font.text_width(prefix)
    };
    if !prefix.is_empty() {
        put(origin, prefix);
    }
    put(origin.offset(fitted, 0), ELLIPSIS);
}

/// One run of text, in ink through the plain call so a backend without inked
/// text sees exactly what it always has.
pub(crate) fn draw(origin: Point, text: &str, font: Font, ink: Ink) {
    match ink {
        Ink::Black => Renderer::draw_text(origin, text, font.id(), font.style()),
        _ => Renderer::draw_text_ink(origin, text, font.id(), font.style(), ink),
    }
}

/// Where the first line of a word-wrapped `text` ends: the byte length of
/// the line, and the offset the next line starts at.
///
/// Breaks at the last space that fits, at a newline, or mid-word when one
/// word is wider than `width`. Always advances at least one character, so a
/// caller looping on it terminates.
pub(crate) fn next_line(text: &str, font: Font, width: i32) -> (usize, usize) {
    let hard = first_line(text).len();
    let (end, _) = fit(head(text, hard), font, width);
    if end == hard {
        let next = if hard < text.len() { hard + 1 } else { hard };
        return (hard, next);
    }
    let window = &text.as_bytes()[..end + next_char(text, end)];
    if let Some(space) = window.iter().rposition(|&byte| byte == b' ') {
        let line = trim_spaces(head(text, space)).len();
        if line > 0 {
            return (line, space + 1);
        }
    }
    // A word wider than the line: break it where it stops fitting.
    let end = if end == 0 { next_char(text, 0) } else { end };
    (end, end)
}

/// `text` up to its first newline.
///
/// Spaces and newlines are matched as bytes, not as Unicode whitespace: the
/// tables and searchers that would bring cost every app a kilobyte.
pub(crate) fn first_line(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut end = 0;
    while end < bytes.len() && bytes[end] != b'\n' {
        end += 1;
    }
    head(text, end)
}

/// `text` without the spaces it ends with.
fn trim_spaces(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == b' ' {
        end -= 1;
    }
    head(text, end)
}

/// The length of the character at `at`, or 0 at the end.
fn next_char(text: &str, at: usize) -> usize {
    // From the lead byte alone, rather than decoding the character: `at` is
    // a boundary, so the byte there says how long the character is.
    match tail(text, at).as_bytes().first() {
        None => 0,
        Some(&lead) if lead < 0x80 => 1,
        Some(&lead) if lead < 0xE0 => 2,
        Some(&lead) if lead < 0xF0 => 3,
        Some(_) => 4,
    }
}

/// `text` up to byte `end`, which callers keep on a char boundary.
///
/// `get` rather than indexing: an index that can fail links core's slice
/// error report, about half a kilobyte in every app. Off a boundary, which
/// nothing here produces, it answers the empty string; a debug build (the
/// tests) stops there instead, so a caller that drifts off one is caught.
pub(crate) fn head(text: &str, end: usize) -> &str {
    debug_assert!(text.is_char_boundary(end), "{end} is not a boundary");
    text.get(..end).unwrap_or_default()
}

/// `text` from byte `start`, which callers keep on a char boundary; see
/// [`head`].
pub(crate) fn tail(text: &str, start: usize) -> &str {
    debug_assert!(text.is_char_boundary(start), "{start} is not a boundary");
    text.get(start..).unwrap_or_default()
}

#[cfg(test)]
mod tests;
