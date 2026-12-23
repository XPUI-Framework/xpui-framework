//! Shapes and inks, and how a canvas with only rectangles and lines draws them.
//!
//! The defaults on [`Surface`] for filled and stroked shapes, thick lines and
//! triangles live here. They decompose each shape into one-pixel rows of
//! [`Surface::fill_rect`] or [`Surface::fill_rect_dither`], so a backend that
//! overrides nothing still draws every component. A backend with native
//! primitives overrides the trait methods, and these never run.

use crate::geometry::{Point, Rect};
use crate::host::Surface;

/// What a shape is painted with.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The foreground colour.
    Black,
    /// The paper: erases, or draws light on dark.
    White,
    /// The backend's grey: a dither that reads as grey on a 1-bit panel, 50%
    /// on most backends and lighter on some. Text drawn in it is drawn in
    /// ink.
    Grey,
    /// The backend's light grey: a sparse dither, a quarter of the pixels in
    /// ink on dessen and embedded-graphics, that black text stays legible
    /// over at every size.
    /// What a selection is highlighted with. A backend with no light grey
    /// of its own draws its [`Grey`](Ink::Grey). Text drawn in it is drawn
    /// in ink.
    LightGrey,
}

/// The outline a filled or stroked region follows inside its rect.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// The rect itself.
    Rect,
    /// The rect with corners rounded to this radius, capped at half the
    /// shorter side.
    Rounded(i32),
    /// The rect with fully round ends: a pill, or a circle when square.
    Capsule,
    /// The largest circle centred in the rect.
    Circle,
}

impl Shape {
    /// The rect this shape occupies within `rect`, and its corner radius.
    ///
    /// A circle is a capsule on the centred square.
    pub fn fit(self, rect: Rect) -> (Rect, i32) {
        let short = rect.width().min(rect.height()).max(0);
        match self {
            Shape::Rect => (rect, 0),
            Shape::Rounded(radius) => (rect, radius.clamp(0, short / 2)),
            Shape::Capsule => (rect, short / 2),
            Shape::Circle => {
                let square = Rect::new(
                    rect.x() + (rect.width() - short) / 2,
                    rect.y() + (rect.height() - short) / 2,
                    short,
                    short,
                );
                (square, short / 2)
            }
        }
    }
}

/// How far row `row` of a rounded rect `height` tall is inset at each end.
///
/// Works in half pixels so each row is judged at its centre: the corner
/// circle's centre is `radius` in from both edges, and the row's distance from
/// it decides the chord.
fn inset(row: i32, height: i32, radius: i32) -> i32 {
    let from_edge = row.min(height - 1 - row);
    if radius <= 0 || from_edge >= radius {
        return 0;
    }
    let off = 2 * (radius - from_edge) - 1;
    let chord = isqrt(4 * radius * radius - off * off);
    // The first column whose centre falls inside the chord.
    (2 * radius - chord).max(0) / 2
}

/// The integer square root, rounded down. Only small values reach it.
fn isqrt(value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    let mut root = 0;
    let mut bit = 1 << 30;
    let mut rest = value;
    while bit > rest {
        bit >>= 2;
    }
    while bit != 0 {
        if rest >= root + bit {
            rest -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}

/// Paints `rect` in `ink` with the canvas's rectangle primitives.
pub(crate) fn span<C: Surface + ?Sized>(canvas: &C, rect: Rect, ink: Ink) {
    if rect.width() <= 0 || rect.height() <= 0 {
        return;
    }
    match ink {
        Ink::Black => canvas.fill_rect(rect, true),
        Ink::White => canvas.fill_rect(rect, false),
        // No light grey on a canvas of rectangles: a backend that has one
        // draws it in its own `fill_shape`.
        Ink::Grey | Ink::LightGrey => canvas.fill_rect_dither(rect, true),
    }
}

/// The default [`Surface::fill_shape`].
///
/// Rows inside the straight middle are merged into one rect, so a rounded
/// button costs two rows per pixel of radius plus one fill.
pub(crate) fn fill<C: Surface + ?Sized>(canvas: &C, rect: Rect, shape: Shape, ink: Ink) {
    let (area, radius) = shape.fit(rect);
    let (x, y, width, height) = (area.x(), area.y(), area.width(), area.height());
    if width <= 0 || height <= 0 {
        return;
    }
    let band = radius.min(height / 2);
    for row in (0..band).chain(height - band..height) {
        let cut = inset(row, height, radius);
        span(canvas, Rect::new(x + cut, y + row, width - 2 * cut, 1), ink);
    }
    span(
        canvas,
        Rect::new(x, y + band, width, height - 2 * band),
        ink,
    );
}

/// The default [`Surface::stroke_shape`]: the shape, less the same shape
/// inset by `width` on every side.
pub(crate) fn stroke<C: Surface + ?Sized>(
    canvas: &C,
    rect: Rect,
    shape: Shape,
    width: i32,
    ink: Ink,
) {
    let (area, radius) = shape.fit(rect);
    let (x, y, area_width, area_height) = (area.x(), area.y(), area.width(), area.height());
    let width = width.max(1);
    if area_width <= 0 || area_height <= 0 {
        return;
    }
    // `width` against half of each side, not `2 * width`, which overflows.
    if width >= area_width - area_width / 2 || width >= area_height - area_height / 2 {
        // The canvas's own fill, which every canvas links already: inlining
        // the raster fill here as well cost 0.6 KB.
        return canvas.fill_shape(rect, shape, ink);
    }
    let inner_height = area_height - 2 * width;
    let inner_radius = (radius - width).max(0);
    let row_spans = |row: i32| {
        let outer = inset(row, area_height, radius);
        let inner_row = row - width;
        if inner_row < 0 || inner_row >= inner_height {
            span(
                canvas,
                Rect::new(x + outer, y + row, area_width - 2 * outer, 1),
                ink,
            );
            return;
        }
        let inner = width + inset(inner_row, inner_height, inner_radius);
        span(canvas, Rect::new(x + outer, y + row, inner - outer, 1), ink);
        span(
            canvas,
            Rect::new(x + area_width - inner, y + row, inner - outer, 1),
            ink,
        );
    };
    // Rows past both curves are two straight sides: one rect each, rather
    // than two spans a row.
    let edge = radius.max(width + inner_radius);
    if radius == 0 {
        // Square corners: each band, `width` rows across the whole width, is
        // one rect, so a rectangle's outline is four fills.
        span(canvas, Rect::new(x, y, area_width, width), ink);
        span(
            canvas,
            Rect::new(x, y + area_height - width, area_width, width),
            ink,
        );
    } else {
        // A plain loop: a chained range costs more code than the test.
        for row in 0..area_height {
            if row < edge || row >= area_height - edge {
                row_spans(row);
            }
        }
    }
    if 2 * edge >= area_height {
        return; // every row is curved
    }
    span(
        canvas,
        Rect::new(x, y + edge, width, area_height - 2 * edge),
        ink,
    );
    span(
        canvas,
        Rect::new(
            x + area_width - width,
            y + edge,
            width,
            area_height - 2 * edge,
        ),
        ink,
    );
}

/// The default [`Surface::draw_thick_line`]: a square pen, `width` on a side,
/// drawn from one end to the other, so a slanted line is no thinner than a
/// straight one and two lines that share an end close their corner.
pub(crate) fn thick_line<C: Surface + ?Sized>(
    canvas: &C,
    from: Point,
    to: Point,
    width: i32,
    ink: Ink,
) {
    // Two lines a pixel of width, so a width from nowhere is not a long loop.
    let width = width.clamp(1, 255);
    let line = |start: Point, end: Point| match ink {
        Ink::Black => canvas.draw_line(start, end),
        _ => plot_line(canvas, start, end, ink),
    };
    if width == 1 {
        return line(from, to);
    }
    // The pen's top-left corner at each end.
    let low = -(width / 2);
    let (start, end) = (from.offset(low, low), to.offset(low, low));
    let (across, down) = ((to.x - from.x).abs(), (to.y - from.y).abs());
    if across == 0 || down == 0 {
        let (x, y) = (start.x.min(end.x), start.y.min(end.y));
        return span(canvas, Rect::new(x, y, across + width, down + width), ink);
    }
    // Slanted: the pen where it starts, then the lines its two leading sides
    // sweep. They share the leading corner, which is drawn once.
    span(canvas, Rect::new(start.x, start.y, width, width), ink);
    let far = width - 1;
    let column = if to.x > from.x { far } else { 0 };
    let row = if to.y > from.y { far } else { 0 };
    for step in 0..width {
        line(start.offset(column, step), end.offset(column, step));
        if step != column {
            line(start.offset(step, row), end.offset(step, row));
        }
    }
}

/// A one-pixel line in `ink`, a pixel at a time: the canvas's own line is
/// ink only. Grey pixels take the dither at their place, as a fill would.
fn plot_line<C: Surface + ?Sized>(canvas: &C, from: Point, to: Point, ink: Ink) {
    let (dx, dy) = ((to.x - from.x).abs(), -(to.y - from.y).abs());
    let (sx, sy) = ((to.x - from.x).signum(), (to.y - from.y).signum());
    let (mut at, mut error) = (from, dx + dy);
    loop {
        span(canvas, Rect::new(at.x, at.y, 1, 1), ink);
        if at == to {
            return;
        }
        let twice = 2 * error;
        if twice >= dy {
            error += dy;
            at.x += sx;
        }
        if twice <= dx {
            error += dx;
            at.y += sy;
        }
    }
}

/// The default [`Surface::fill_triangle`]: one span per row between the
/// edges that cross it.
pub(crate) fn triangle<C: Surface + ?Sized>(
    canvas: &C,
    first: Point,
    second: Point,
    third: Point,
    ink: Ink,
) {
    let mut corners = [first, second, third];
    corners.sort_unstable_by_key(|corner| corner.y);
    let [top, mid, low] = corners;
    // Where the edge from `corner` to `end` crosses row `y`, as the leftmost and
    // rightmost pixel: one pixel for a slanted edge, both ends for a flat one.
    let cross = |corner: Point, end: Point, y: i32| {
        if end.y == corner.y {
            (corner.x.min(end.x), corner.x.max(end.x))
        } else {
            let x = corner.x + (end.x - corner.x) * (y - corner.y) / (end.y - corner.y);
            (x, x)
        }
    };
    // Only the rows on the screen: a corner far off it would otherwise cost
    // a span call for every row of the bounding box.
    let height = canvas.screen_size().height;
    for y in top.y.max(0)..=low.y.min(height - 1) {
        let long = cross(top, low, y);
        let short = if y < mid.y {
            cross(top, mid, y)
        } else {
            cross(mid, low, y)
        };
        let (left, right) = (long.0.min(short.0), long.1.max(short.1));
        span(canvas, Rect::new(left, y, right - left + 1, 1), ink);
    }
}

#[cfg(test)]
mod tests;
