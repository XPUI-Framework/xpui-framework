//! A text over several lines: found by walking the string while it is
//! measured and drawn, never stored.
//!
//! Reached only through [`LINES`], which only `Text::line_limit` names, so an
//! app that never wraps text links none of this.

use super::{Text, TextAlignment};
use crate::geometry::{Point, Size};
use crate::host::text_layout::{ELLIPSIS, cut, draw, first_line, next_line};
use crate::layout::UNBOUNDED;

/// How a wrapped text measures and draws.
pub(crate) struct Lines {
    pub(super) measure: fn(&Text, i32) -> Size,
    pub(super) render: fn(&Text, Point),
}

pub(super) static LINES: Lines = Lines { measure, render };

/// Calls `each(line, more)` for each line drawn in `width`, where `more`
/// says text follows that the limit leaves out.
pub(super) fn for_each_line(text: &Text, width: i32, mut each: impl FnMut(&str, bool)) {
    let mut rest = text.content.as_str();
    let mut drawn = 0u32;
    loop {
        drawn += 1;
        let last = text.lines != 0 && drawn >= u32::from(text.lines);
        if last || rest.is_empty() {
            let line = first_line(rest);
            return each(line, rest.len() > line.len());
        }
        let (end, next) = next_line(rest, text.font, width);
        if next >= rest.len() {
            return each(&rest[..end], false);
        }
        each(&rest[..end], false);
        rest = &rest[next..];
    }
}

fn measure(text: &Text, width: i32) -> Size {
    let natural = text.font.text_width(&text.content);
    let line = text.font.line_height();
    if natural <= width && first_line(&text.content).len() == text.content.len() {
        return Size::new(natural, line);
    }
    let mut count = 0;
    let mut widest = 0;
    for_each_line(text, width, |run, more| {
        count += 1;
        // A cut line ends in the ellipsis, which fills what it was offered;
        // offered no limit, it is the run and the ellipsis.
        let ellipsis = if width >= UNBOUNDED {
            text.font.text_width(ELLIPSIS)
        } else {
            width
        };
        let drawn = text.font.text_width(run) + if more { ellipsis } else { 0 };
        widest = widest.max(drawn.min(width));
    });
    // Offered an unbounded width, it is as wide as its widest line.
    let wide = if width >= UNBOUNDED { widest } else { width };
    Size::new(wide, count * line)
}

fn render(text: &Text, origin: Point) {
    let width = text.measured.width;
    let height = text.font.line_height();
    let mut at = origin;
    for_each_line(text, width, |run, more| {
        let used = if more {
            width
        } else {
            text.font.text_width(run)
        };
        let x = match text.alignment {
            TextAlignment::Leading => 0,
            TextAlignment::Center => (width - used).max(0) / 2,
            TextAlignment::Trailing => (width - used).max(0),
        };
        if more || used > width {
            cut(at.offset(x, 0), run, text.font, width, text.ink, more);
        } else if !run.is_empty() {
            draw(at.offset(x, 0), run, text.font, text.ink);
        }
        at = at.offset(0, height);
    });
}
