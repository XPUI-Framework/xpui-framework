//! The node a frame lays out by: fixed sizes, SwiftUI's whole rule, or the
//! choice a written-out `Frame` makes when it is built.

use super::frame::{Frame, INFINITY, sealed::FrameSpec};
use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::view::{Interactions, Node, Stacking, View};

/// One axis: the least and the most, a fixed size being both. Unset, the
/// least is `i32::MIN` and the most `i32::MAX`, so the rule below needs no
/// test of its own for either.
#[derive(Clone, Copy)]
pub struct Span {
    least: i32,
    most: i32,
}

impl Span {
    /// The span of a frame's fields for one axis, negative being unset.
    #[inline(always)]
    fn of(fixed: i32, least: i32, most: i32) -> Span {
        if fixed >= 0 {
            return Span {
                least: fixed,
                most: fixed,
            };
        }
        debug_assert!(
            least < 0 || most < 0 || least <= most,
            "a frame's least is above its most: {least} > {most}"
        );
        Span {
            least: if least < 0 { i32::MIN } else { least },
            most: if most < 0 { i32::MAX } else { most },
        }
    }

    /// A fixed axis offers and is its size; a natural one passes the offer
    /// on and is the child's.
    fn fixed(self, natural: i32) -> i32 {
        if self.least == i32::MIN {
            natural
        } else {
            self.least
        }
    }

    /// SwiftUI's offer: the frame's, kept to the bounds.
    fn offer(self, offered: i32) -> i32 {
        offered.min(self.most).max(self.least)
    }

    /// SwiftUI's size: the child's, held toward the room by a set bound. An
    /// unbounded offer, a scroll view's length, is no room to take, so the
    /// child's size stands in. One copy, whatever the child or message.
    #[inline(never)]
    fn extent(self, offered: i32, child: i32) -> i32 {
        let room = match offered >= INFINITY {
            true => child,
            false => self.offer(offered),
        };
        // An unset bound reaches past any room, so it leaves the child's
        // size as it is.
        let below = if self.least == i32::MIN {
            i32::MAX
        } else {
            room
        };
        let above = if self.most == i32::MAX {
            i32::MIN
        } else {
            room
        };
        self.least.max(child.min(below)).max(above).min(self.most)
    }

    /// Takes all it is offered: a most of `INFINITY`.
    fn fills(self) -> bool {
        self.most >= INFINITY && self.most != i32::MAX
    }
}

/// Both axes.
#[derive(Clone, Copy)]
pub struct Bounds {
    width: Span,
    height: Span,
}

impl Bounds {
    /// The axes held to one size: a fixed size, or a least equal to a most.
    fn fixed_axes(self) -> u8 {
        let one = |span: Span| u8::from(span.least == span.most);
        (one(self.height) * super::fixed_axes::HEIGHT)
            | (one(self.width) * super::fixed_axes::WIDTH)
    }

    #[inline(always)]
    fn of(frame: &Frame) -> Bounds {
        Bounds {
            width: Span::of(frame.width, frame.min_width, frame.max_width),
            height: Span::of(frame.height, frame.min_height, frame.max_height),
        }
    }
}

/// How a frame offers and sizes, and what it keeps to do it.
pub trait Kind {
    /// What the frame keeps of a [`Frame`].
    type Bounds: Copy;
    fn bounds(frame: &Frame) -> Self::Bounds;
    fn offer(bounds: Self::Bounds, available: Size) -> Size;
    fn extent(bounds: Self::Bounds, available: Size, child: Size) -> Size;
    fn flexible(bounds: Self::Bounds) -> bool;
    /// The axes the frame fixes to one size, as `fixed_axes` bits.
    fn fixed_axes(bounds: Self::Bounds) -> u8;
}

/// Fixed sizes only: a size per axis, negative where it is natural.
pub struct Fixed;

/// A fixed axis is its size; a natural one is `natural`.
#[inline(always)]
fn fixed(size: i32, natural: i32) -> i32 {
    if size < 0 { natural } else { size }
}

impl Kind for Fixed {
    type Bounds = Size;
    #[inline(always)]
    fn bounds(frame: &Frame) -> Size {
        // Not `Size::new`, which makes an unset axis zero.
        Size {
            width: frame.width,
            height: frame.height,
        }
    }
    fn offer(bounds: Size, available: Size) -> Size {
        Size::new(
            fixed(bounds.width, available.width),
            fixed(bounds.height, available.height),
        )
    }
    fn extent(bounds: Size, _: Size, child: Size) -> Size {
        Self::offer(bounds, child)
    }
    fn flexible(_: Size) -> bool {
        false
    }
    fn fixed_axes(bounds: Size) -> u8 {
        let height = u8::from(bounds.height >= 0) * super::fixed_axes::HEIGHT;
        height | (u8::from(bounds.width >= 0) * super::fixed_axes::WIDTH)
    }
}

/// SwiftUI's whole rule.
pub struct Bounded;

impl Kind for Bounded {
    type Bounds = Bounds;
    #[inline(always)]
    fn bounds(frame: &Frame) -> Bounds {
        Bounds::of(frame)
    }
    fn offer(bounds: Bounds, available: Size) -> Size {
        Size::new(
            bounds.width.offer(available.width),
            bounds.height.offer(available.height),
        )
    }
    fn extent(bounds: Bounds, available: Size, child: Size) -> Size {
        Size::new(
            bounds.width.extent(available.width, child.width),
            bounds.height.extent(available.height, child.height),
        )
    }
    // One copy, not one per child.
    #[inline(never)]
    fn flexible(bounds: Bounds) -> bool {
        bounds.width.fills() || bounds.height.fills()
    }
    fn fixed_axes(bounds: Bounds) -> u8 {
        bounds.fixed_axes()
    }
}

/// One of the two layouts, over the spans a written-out `Frame` keeps.
pub struct Table {
    offer: fn(Bounds, Size) -> Size,
    extent: fn(Bounds, Size, Size) -> Size,
    flexible: fn(Bounds) -> bool,
}

/// The fixed layout over spans: a fixed axis is its least.
static FIXED: Table = Table {
    offer: |bounds, available| {
        Size::new(
            bounds.width.fixed(available.width),
            bounds.height.fixed(available.height),
        )
    },
    extent: |bounds, _, child| {
        Size::new(
            bounds.width.fixed(child.width),
            bounds.height.fixed(child.height),
        )
    },
    flexible: |_| false,
};

static BOUNDED: Table = Table {
    offer: Bounded::offer,
    extent: Bounded::extent,
    flexible: Bounded::flexible,
};

/// A written-out `Frame`: the layout picked when it is built, so a literal
/// with no least or most links only the fixed one.
pub struct Literal;

impl Kind for Literal {
    type Bounds = (Bounds, &'static Table);
    #[inline(always)]
    fn bounds(frame: &Frame) -> (Bounds, &'static Table) {
        let across = frame.width < 0 && (frame.min_width >= 0 || frame.max_width >= 0);
        let down = frame.height < 0 && (frame.min_height >= 0 || frame.max_height >= 0);
        let table = match across || down {
            true => &BOUNDED,
            false => &FIXED,
        };
        (Bounds::of(frame), table)
    }
    fn offer((bounds, table): Self::Bounds, available: Size) -> Size {
        (table.offer)(bounds, available)
    }
    fn extent((bounds, table): Self::Bounds, available: Size, child: Size) -> Size {
        (table.extent)(bounds, available, child)
    }
    fn flexible((bounds, table): Self::Bounds) -> bool {
        (table.flexible)(bounds)
    }
    fn fixed_axes((bounds, _): Self::Bounds) -> u8 {
        bounds.fixed_axes()
    }
}

/// A view in a frame: built by [`frame`](crate::Modifiers::frame).
pub struct Framed<V: ?Sized, K: Kind> {
    bounds: K::Bounds,
    alignment: Alignment2D,
    measured: Size,
    /// Where the child sits, from the frame's own corner.
    offset: Point,
    // Last, so a frame of any child is also a frame of `dyn Node`, and the
    // layout below is shared by every child.
    child: V,
}

impl<V, K: Kind> Framed<V, K> {
    #[inline(always)]
    pub(crate) fn new<F: FrameSpec<Kind = K>>(child: V, frame: F) -> Self {
        let frame = frame.frame();
        Framed {
            bounds: K::bounds(&frame),
            alignment: frame.alignment,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
            child,
        }
    }
}

impl<M, K: Kind> Framed<dyn Node<M> + '_, K> {
    #[inline(never)]
    fn measure_dyn(&mut self, available: Size) {
        let bounds = self.bounds;
        super::fixed_axes::enter(K::fixed_axes(bounds));
        self.child.measure(K::offer(bounds, available));
        super::fixed_axes::leave();
        let child = self.child.size();
        self.measured = K::extent(bounds, available, child);
        // A child bigger than the frame overflows it about the alignment.
        self.offset = self.alignment.place(self.measured, child);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M, K: Kind> crate::view::engine::ANode<M> for Framed<V, K> {}
impl<V: Node<M>, M, K: Kind> Node<M> for Framed<V, K> {
    fn measure(&mut self, available: Size) {
        Framed::<dyn Node<M>, K>::measure_dyn(self, available);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        super::placed::render_at(&self.child, origin, self.offset);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        super::placed::interactions_at(&mut self.child, origin, self.offset, out);
    }

    /// Flexible exactly when a most is `INFINITY` on an axis it does not
    /// fix; otherwise it states a size and hides its child's flexibility.
    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: K::flexible(self.bounds),
            counts_across: true,
        }
    }
}

impl<V: Node<M>, M, K: Kind> View<M> for Framed<V, K> {
    crate::view::primitive!(M);
}
