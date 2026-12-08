//! Gives a view a fixed size, centring it in the space that makes.

use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::view::{Element, Interactions, Node, Stacking};

/// Gives a view a fixed size, centring it in the space that makes.
///
/// Built by [`frame`](crate::Modifiers::frame) and
/// [`frame_aligned`](crate::Modifiers::frame_aligned).
///
/// A "−" glyph is a few pixels wide, but the control it stands for is a
/// row-height square. Framing it keeps the glyph where the eye expects it, and
/// gives [`Tappable`](crate::Tappable) a sensible rect to grow from.
///
/// ```rust
/// # use xpui::{Icon, IconRef, Modifiers, Text};
/// # /// What a backend publishes; the framework only ever sees the number.
/// # #[derive(Copy, Clone)]
/// # enum Glyph { Sun }
/// # impl From<Glyph> for IconRef {
/// #     fn from(glyph: Glyph) -> IconRef { IconRef::new(glyph as u16) }
/// # }
/// # xpui::testing::install();
/// # let row_height = 44;
/// Modifiers::<()>::frame(Text::new("-"), row_height, row_height); // a square tap zone
/// Modifiers::<()>::frame(Icon::new(Glyph::Sun), 0, row_height);   // 0 keeps that axis natural
/// ```
///
/// `Text` and `Icon` are views for *every* message type, so a frame built from
/// a bare one has to name which is meant, inside a stack as much as outside
/// one: `Frame` does not mention the message type, so nothing infers it.
pub struct Frame<V: ?Sized> {
    width: Option<i32>,
    height: Option<i32>,
    alignment: Alignment2D,
    measured: Size,
    /// Where the child sits, from the frame's own corner.
    offset: Point,
    // Last, so a frame of any child is also a frame of `dyn Node`, and the
    // layout below can be shared by every child rather than copied for each.
    child: V,
}

impl<V> Frame<V> {
    /// `child` with neither dimension fixed yet.
    pub(crate) fn new(child: V) -> Self {
        Frame {
            child,
            width: None,
            height: None,
            alignment: Alignment2D::CENTER,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
        }
    }

    /// Fixes the width, or leaves it natural when `width` is zero or less.
    pub fn width(mut self, width: i32) -> Self {
        self.width = (width > 0).then_some(width);
        self
    }

    /// Fixes the height, or leaves it natural when `height` is zero or less.
    pub fn height(mut self, height: i32) -> Self {
        self.height = (height > 0).then_some(height);
        self
    }

    /// Places the child in the frame by `alignment`, centred unless this is
    /// called.
    pub fn align(mut self, alignment: Alignment2D) -> Self {
        self.alignment = alignment;
        self
    }
}

impl<M> Frame<dyn Node<M> + '_> {
    #[inline(never)]
    fn measure_dyn(&mut self, available: Size) {
        self.child.measure(Size::new(
            self.width.unwrap_or(available.width),
            self.height.unwrap_or(available.height),
        ));

        let child = self.child.size();
        self.measured = Size::new(
            self.width.unwrap_or(child.width).max(child.width),
            self.height.unwrap_or(child.height).max(child.height),
        );
        self.offset = self.alignment.offset(self.measured, child);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Frame<V> {}
impl<V: Node<M>, M> Node<M> for Frame<V> {
    fn measure(&mut self, available: Size) {
        Frame::<dyn Node<M>>::measure_dyn(self, available);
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

    /// Fixed. A frame states a size deliberately, so it counts even around a
    /// spacer.
    fn stacking(&self) -> Stacking {
        Stacking::FIXED
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Frame<V> {}
impl<V: Node<M>, M> Element<M> for Frame<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
