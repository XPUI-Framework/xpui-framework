//! A text over several lines: found by walking the string while it is
//! measured and drawn, never stored.
//!
//! Reached only through [`LINES`], which only `Text::line_limit` names, so an
//! app that never wraps text links none of this.

use super::{Look, TextAlignment};
use crate::geometry::{Point, Size};
use crate::host::text_layout::{ELLIPSIS, cut, draw, first_line, head, next_line, tail};
use crate::layout::INFINITY;

/// How a wrapped or shrinking text measures and draws.
pub(crate) struct Lines {
    pub(super) measure: fn(&Look, &str, i32) -> Size,
    pub(super) render: fn(&Look, &str, Point),
    /// Whether the text steps down to a smaller font before it is cut, so
    /// `line_limit` keeps this table rather than naming [`LINES`].
    pub(super) shrinks: bool,
}

pub(super) static LINES: Lines = Lines {
    measure,
    render,
    shrinks: false,
};

/// Calls `each(line, more)` for each line drawn in `width`, where `more`
/// says text follows that the limit leaves out. `each` is a `dyn`, so
/// measuring and drawing share one copy of the walk.
pub(super) fn for_each_line(
    text: &Look,
    content: &str,
    width: i32,
    each: &mut dyn FnMut(&str, bool),
) {
    let mut rest = content;
    let mut drawn = 0u32;
    loop {
        drawn += 1;
        let last = text.lines != 0 && drawn >= u32::from(text.lines);
        if last || rest.is_empty() {
            let line = first_line(rest);
            return each(line, rest.len() > line.len());
        }
        let (end, next) = next_line(rest, text.font(), width);
        if next >= rest.len() {
            return each(head(rest, end), false);
        }
        each(head(rest, end), false);
        rest = tail(rest, next);
    }
}

pub(super) fn measure(text: &Look, content: &str, width: i32) -> Size {
    let natural = text.font().text_width(content);
    let line = text.font().line_height();
    if natural <= width && first_line(content).len() == content.len() {
        return Size::exact(natural, line);
    }
    let mut count = 0;
    let mut widest = 0;
    for_each_line(text, content, width, &mut |run, more| {
        count += 1;
        // A cut line ends in the ellipsis, which fills what it was offered;
        // offered no limit, it is the run and the ellipsis.
        let ellipsis = if width >= INFINITY {
            text.font().text_width(ELLIPSIS)
        } else {
            width
        };
        let drawn = text.font().text_width(run) + if more { ellipsis } else { 0 };
        widest = widest.max(drawn.min(width));
    });
    // Offered an unbounded width, it is as wide as its widest line.
    let wide = if width >= INFINITY { widest } else { width };
    Size::exact(wide, count * line)
}

pub(super) fn render(text: &Look, content: &str, origin: Point) {
    text.describe(content, origin);
    let width = text.measured.width;
    let height = text.font().line_height();
    let mut at = origin;
    for_each_line(text, content, width, &mut |run, more| {
        let used = if more {
            width
        } else {
            text.font().text_width(run)
        };
        let x = match text.alignment {
            TextAlignment::Leading => 0,
            TextAlignment::Center => (width - used).max(0) / 2,
            TextAlignment::Trailing => (width - used).max(0),
        };
        if more || used > width {
            cut(at.offset(x, 0), run, text.font(), width, text.ink, more);
        } else if !run.is_empty() {
            draw(at.offset(x, 0), run, text.font(), text.ink);
        }
        at = at.offset(0, height);
    });
}
