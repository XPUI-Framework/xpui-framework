//! The default drawing of shapes, lines and triangles, for a backend to fall
//! back on.
//!
//! A backend that overrides a [`Canvas`] call with a native primitive can
//! call these for the cases its primitive does not draw the way the default
//! does: an ink it has no paint for, say. They draw through the canvas's own
//! [`fill_rect`](Canvas::fill_rect), [`fill_rect_dither`](Canvas::fill_rect_dither)
//! and [`draw_line`](Canvas::draw_line), never through the call being
//! overridden, so falling back cannot recurse.

use crate::geometry::{Point, Rect};
use crate::host::{Canvas, Ink, Shape};

use super::shapes;

/// The default [`Canvas::fill_shape`].
pub fn fill_shape<C: Canvas + ?Sized>(canvas: &C, rect: Rect, shape: Shape, ink: Ink) {
    shapes::fill(canvas, rect, shape, ink);
}

/// The default [`Canvas::stroke_shape`].
pub fn stroke_shape<C: Canvas + ?Sized>(
    canvas: &C,
    rect: Rect,
    shape: Shape,
    width: i32,
    ink: Ink,
) {
    shapes::stroke(canvas, rect, shape, width, ink);
}

/// The default [`Canvas::draw_thick_line`].
pub fn thick_line<C: Canvas + ?Sized>(canvas: &C, from: Point, to: Point, width: i32, ink: Ink) {
    shapes::thick_line(canvas, from, to, width, ink);
}

/// The default [`Canvas::fill_triangle`].
pub fn fill_triangle<C: Canvas + ?Sized>(canvas: &C, a: Point, b: Point, c: Point, ink: Ink) {
    shapes::triangle(canvas, a, b, c, ink);
}
