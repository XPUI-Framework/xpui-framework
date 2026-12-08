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
use crate::view::{Element, Interactions, Node};

/// Implements `ANode` and `Element` for a layer, which lowers to itself.
macro_rules! layer_element {
    ($name:ident < $($param:ident),+ >) => {
        #[cfg(not(feature = "engine"))]
        impl<M, $($param: Node<M>),+> crate::view::engine::ANode<M> for $name<$($param),+> {}
        #[cfg(not(feature = "engine"))]
        impl<M, $($param: Node<M>),+> crate::view::engine::AnElement<M> for $name<$($param),+> {}
        impl<M, $($param: Node<M>),+> Element<M> for $name<$($param),+> {
            #[inline(always)]
            fn lower(self) -> impl Node<M> {
                self
            }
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
#[cfg(not(feature = "engine"))]
impl<M, A: Area, C: Node<M>> crate::view::engine::AnElement<M> for Place<A, C> {}
impl<M, A: Area, C: Node<M>> Element<M> for Place<A, C> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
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
layer_element!(Over<C, S>);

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
layer_element!(Behind<C, S>);

/// The second view, if any, the line under the child: centred at the bottom
/// of all there is, at least `tall` high, `gap` below what the child is
/// left. Measured and drawn before the child, declared after it, and
/// stepping aside while the child holds a dialog.
pub(crate) struct Footer<C, S> {
    pub(crate) gap: i32,
    pub(crate) tall: i32,
    pub(crate) child: C,
    pub(crate) second: Option<S>,
    pub(crate) second_at: Point,
}

impl<M, C: Node<M>, S: Node<M>> Node<M> for Footer<C, S> {
    fn measure(&mut self, available: Size) {
        let offer = match &mut self.second {
            Some(second) => {
                second.measure(available);
                let size = second.size();
                self.second_at = Point::new(
                    (available.width - size.width) / 2,
                    available.height - size.height,
                );
                let line = size.height.max(self.tall);
                Size::new(available.width, (available.height - line - self.gap).max(0))
            }
            None => available,
        };
        self.child.measure(offer);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.second
            .render(origin.offset(self.second_at.x, self.second_at.y));
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        if !out.has_captured() {
            self.second
                .interactions(origin.offset(self.second_at.x, self.second_at.y), out);
        }
    }
}
layer_element!(Footer<C, S>);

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
#[cfg(not(feature = "engine"))]
impl<M, C: Node<M>, S: Node<M>, const GAP: i32> crate::view::engine::AnElement<M>
    for Trailing<C, S, GAP>
{
}
impl<M, C: Node<M>, S: Node<M>, const GAP: i32> Element<M> for Trailing<C, S, GAP> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
