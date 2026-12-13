//! The default drawing of shapes, lines and triangles, for a backend to fall
//! back on.
//!
//! A backend that overrides a [`Surface`] call with a native primitive can
//! call these for the cases its primitive does not draw the way the default
//! does: an ink it has no paint for, say. They draw through the canvas's own
//! [`fill_rect`](Surface::fill_rect), [`fill_rect_dither`](Surface::fill_rect_dither)
//! and [`draw_line`](Surface::draw_line), never through the call being
//! overridden, so falling back cannot recurse.

use crate::geometry::{Point, Rect};
use crate::host::{Ink, Shape, Surface};

use super::shapes;

/// The default [`Surface::fill_shape`].
pub fn fill_shape<C: Surface + ?Sized>(canvas: &C, rect: Rect, shape: Shape, ink: Ink) {
    shapes::fill(canvas, rect, shape, ink);
}

/// The default [`Surface::stroke_shape`].
pub fn stroke_shape<C: Surface + ?Sized>(
    canvas: &C,
    rect: Rect,
    shape: Shape,
    width: i32,
    ink: Ink,
) {
    shapes::stroke(canvas, rect, shape, width, ink);
}

/// The default [`Surface::draw_thick_line`].
pub fn thick_line<C: Surface + ?Sized>(canvas: &C, from: Point, to: Point, width: i32, ink: Ink) {
    shapes::thick_line(canvas, from, to, width, ink);
}

/// The default [`Surface::fill_triangle`].
pub fn fill_triangle<C: Surface + ?Sized>(
    canvas: &C,
    first: Point,
    second: Point,
    third: Point,
    ink: Ink,
) {
    shapes::triangle(canvas, first, second, third, ink);
}
