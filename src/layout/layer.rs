//! The layers a screen is laid out from: a view and a second view placed
//! round it.
//!
//! What a layer does differs from a stack in three ways: which child is
//! measured first, which is drawn first, and which declares first. A layer
//! keeps no size of its own: it reports its child's, and the screen it
//! builds keeps the one size anything asks it for. Each
//! layer is its own small type, generic over its two children, so a screen
//! built from them holds them inline: one tree, no box per layer, and code
//! only for the layers a screen uses.

use crate::geometry::{Point, Rect, Size};
use crate::view::{Interactions, Node, View};

/// Implements `ANode` and `View` for a layer, which lowers to itself.
macro_rules! layer_view {
    ($name:ident < $($param:ident),+ >) => {
        #[cfg(not(feature = "engine"))]
        impl<M, $($param: Node<M>),+> crate::view::engine::ANode<M> for $name<$($param),+> {}
        impl<M, $($param: Node<M>),+> View<M> for $name<$($param),+> {
            crate::view::primitive!(M);
        }
    };
}

/// Where a [`Place`] puts its child: asked once a frame, when the layer is
/// measured, and its origin kept for the passes that place.
pub(crate) trait Area {
    fn rect(&self) -> Rect;
}

/// The child offered the area's size, at its origin.
pub(crate) struct Place<A, C> {
    pub(crate) area: A,
    pub(crate) child: C,
    /// Where the area started when last measured.
    pub(crate) at: Point,
}

impl<M, A: Area, C: Node<M>> Node<M> for Place<A, C> {
    fn measure(&mut self, _available: Size) {
        let rect = self.area.rect();
        self.at = rect.origin;
        self.child.measure(rect.size);
    }

    fn size(&self) -> Size {
        let at = self.at;
        let child = self.child.size();
        Size::new(at.x + child.width, at.y + child.height)
    }

    fn render(&self, origin: Point) {
        let at = self.at;
        self.child.render(origin.offset(at.x, at.y));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let at = self.at;
        self.child.interactions(origin.offset(at.x, at.y), out);
    }
}

#[cfg(not(feature = "engine"))]
impl<M, A: Area, C: Node<M>> crate::view::engine::ANode<M> for Place<A, C> {}
impl<M, A: Area, C: Node<M>> View<M> for Place<A, C> {
    crate::view::primitive!(M);
}

/// The second view over the child, both offered all there is: measured,
/// drawn and declared after it.
pub(crate) struct Over<C, S> {
    pub(crate) child: C,
    pub(crate) second: S,
}

impl<M, C: Node<M>, S: Node<M>> Node<M> for Over<C, S> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        self.second.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        self.second.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        self.second.interactions(origin, out);
    }
}
layer_view!(Over<C, S>);

/// The second view behind the child: measured and declared after it, drawn
/// before it, and its controls step aside while the child holds a dialog.
pub(crate) struct Behind<C, S> {
    pub(crate) child: C,
    pub(crate) second: S,
}

impl<M, C: Node<M>, S: Node<M>> Node<M> for Behind<C, S> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        self.second.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.second.render(origin);
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        // A dialog the child holds would leave them live under it.
        if !out.has_captured() {
            self.second.interactions(origin, out);
        }
    }
}
layer_view!(Behind<C, S>);

/// Two lines under the child, if given: `under` centred at the bottom of all
/// there is, and `second` centred at the bottom of what `under` and a `gap`
/// leave, at least `tall` high, a line that tall kept with no second view;
/// the child above, `gap` clear. Measured and drawn before the child,
/// declared after it, and stepping aside while the child holds a dialog.
/// One layer for both, so its code is linked once.
pub(crate) struct Footer<C, S> {
    pub(crate) gap: i32,
    pub(crate) tall: i32,
    pub(crate) child: C,
    pub(crate) second: Option<S>,
    pub(crate) second_at: Point,
    pub(crate) under: Option<S>,
    pub(crate) under_at: Point,
}

/// What a [`Footer`]'s child is offered out of `available` over a second
/// view `second` big, a line at least `tall` and `gap` between them; and
/// where the second goes.
pub(crate) fn over(available: Size, second: Size, gap: i32, tall: i32) -> (Size, Point) {
    let at = Point::new(
        (available.width - second.width) / 2,
        available.height - second.height,
    );
    let line = second.height.max(tall);
    let height = (available.height - line - gap).max(0);
    (Size::new(available.width, height), at)
}

/// Measures a [`Footer`]'s `line`, if given, in `room` and puts it at `at`:
/// what is left above it. Out of line, so both lines share one copy.
#[inline(never)]
fn line<M, S: Node<M>>(
    line: &mut Option<S>,
    room: Size,
    gap: i32,
    tall: i32,
    at: &mut Point,
) -> Size {
    match line {
        Some(line) => {
            line.measure(room);
            let (left, place) = over(room, line.size(), gap, tall);
            *at = place;
            left
        }
        None if tall > 0 => over(room, Size::ZERO, gap, tall).0,
        None => room,
    }
}

impl<M, C: Node<M>, S: Node<M>> Node<M> for Footer<C, S> {
    fn measure(&mut self, available: Size) {
        let room = line(&mut self.under, available, self.gap, 0, &mut self.under_at);
        let offer = line(
            &mut self.second,
            room,
            self.gap,
            self.tall,
            &mut self.second_at,
        );
        self.child.measure(offer);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.second
            .render(origin.offset(self.second_at.x, self.second_at.y));
        self.under
            .render(origin.offset(self.under_at.x, self.under_at.y));
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        if !out.has_captured() {
            self.second
                .interactions(origin.offset(self.second_at.x, self.second_at.y), out);
            self.under
                .interactions(origin.offset(self.under_at.x, self.under_at.y), out);
        }
    }
}
layer_view!(Footer<C, S>);

/// The second view, if any, on the right, measured first; the child given
/// what it leaves, less `GAP` when it takes room.
pub(crate) struct Trailing<C, S, const GAP: i32> {
    pub(crate) child: C,
    pub(crate) second: Option<S>,
    /// How far right the second view starts: it is at the top.
    pub(crate) second_x: i32,
}

impl<M, C: Node<M>, S: Node<M>, const GAP: i32> Node<M> for Trailing<C, S, GAP> {
    fn measure(&mut self, available: Size) {
        self.second.measure(available);
        let width = self.second.size().width;
        let offer = match width > 0 {
            true => {
                self.second_x = available.width - width;
                Size::new(available.width - width - GAP, available.height)
            }
            false => available,
        };
        self.child.measure(offer);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        self.second.render(origin.offset(self.second_x, 0));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        self.second
            .interactions(origin.offset(self.second_x, 0), out);
    }
}

#[cfg(not(feature = "engine"))]
impl<M, C: Node<M>, S: Node<M>, const GAP: i32> crate::view::engine::ANode<M>
    for Trailing<C, S, GAP>
{
}
impl<M, C: Node<M>, S: Node<M>, const GAP: i32> View<M> for Trailing<C, S, GAP> {
    crate::view::primitive!(M);
}
