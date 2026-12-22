//! A text that steps down to a smaller interface font before it is cut.
//!
//! Reached only through [`SHRINK`], which only `Text::shrink_to_fit` names,
//! so an app that never shrinks text links none of this. The font is chosen
//! again from the measured width when the text is drawn, rather than kept: a
//! text that does not fit a width fits no narrower one, so the same width
//! chooses the same font, and a `Look` holds no byte more.

use super::Look;
use super::lines::{self, Lines, for_each_line};
use crate::geometry::{Point, Size};
use crate::host::Font;

pub(super) static SHRINK: Lines = Lines {
    measure,
    render,
    shrinks: true,
};

fn measure(text: &Look, content: &str, width: i32) -> Size {
    lines::measure(&drawn(text, content, width), content, width)
}

fn render(text: &Look, content: &str, origin: Point) {
    lines::render(&drawn(text, content, text.measured.width), content, origin);
}

/// `text` in the font it is drawn in at `width`: its own when it fits, else
/// the first smaller interface font it fits in, else the smallest.
fn drawn(text: &Look, content: &str, width: i32) -> Look {
    let mut look = *text;
    // Two steps at most, from the title's face to the smallest, whatever a
    // host answers for its roles.
    for _ in 0..2 {
        if fits(&look, content, width) {
            break;
        }
        match smaller(look.font()) {
            Some(font) => look.set_font(font),
            None => break,
        }
    }
    look
}

/// Whether `text` is drawn in `width` with nothing cut: no line ends in the
/// ellipsis, and none is wider than `width`.
fn fits(text: &Look, content: &str, width: i32) -> bool {
    let mut whole = true;
    for_each_line(text, content, width, &mut |run, more| {
        whole = whole && !more && text.font().text_width(run) <= width;
    });
    whole
}

/// The next smaller interface font than `font`, in its style: the interface
/// face below the title's, the small one below the interface face, and none
/// below the small one or beside any other face.
fn smaller(font: Font) -> Option<Font> {
    let id = font.id();
    let next = if id == Font::ui().id() {
        Font::ui_small()
    } else if id == Font::title().id() {
        Font::ui()
    } else {
        return None;
    };
    // A host that gives two roles one face, or ships no small one, has no
    // smaller step there.
    (next.is_available() && next.id() != id).then(|| next.with_style(font.style()))
}

#[cfg(test)]
mod tests;
