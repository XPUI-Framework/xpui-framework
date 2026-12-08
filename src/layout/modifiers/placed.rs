//! The walk every one-child modifier shares: its child drawn, and its
//! controls declared, at the offset its `measure` worked out.
//!
//! One copy for every modifier, rather than one per modifier and child type:
//! the offset is plain data, and the child is reached through its vtable.

use crate::geometry::Point;
use crate::view::{Interactions, Node};

/// Draws `child` at `offset` from `origin`.
#[inline(never)]
pub(crate) fn render_at<M>(child: &dyn Node<M>, origin: Point, offset: Point) {
    child.render(origin.offset(offset.x, offset.y));
}

/// Declares `child`'s controls at `offset` from `origin`.
#[inline(never)]
pub(crate) fn interactions_at<M>(
    child: &mut dyn Node<M>,
    origin: Point,
    offset: Point,
    out: &mut Interactions<M>,
) {
    child.interactions(origin.offset(offset.x, offset.y), out);
}
