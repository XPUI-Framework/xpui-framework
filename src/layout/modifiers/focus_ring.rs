//! A ring around a view while it holds the key focus.

use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Element, Interactions, Node, Stacking};

use super::selection::{AROUND, mark_behind, mark_over};

/// How far outside the view the ring sits, and how wide it is.
const OUTSET: i32 = 4;
const WIDTH: i32 = 3;

/// How far a ring reaches outside what it surrounds.
pub(crate) const RING_REACH: i32 = OUTSET + WIDTH;

/// The space between controls side by side, so a focus ring stays clear.
///
/// The ring round one control stays 2 px from the next: what
/// [`HStack::controls`](crate::HStack::controls) and
/// [`VStack::controls`](crate::VStack::controls) put between them.
pub const CONTROL_SPACING: i32 = RING_REACH + 2;

/// A view outlined while something inside it holds the key focus: 3 pixels
/// wide, 4 outside its bounds.
///
/// Built by [`focus_ring`](crate::Modifiers::focus_ring). A finger never
/// sees it; a person walking the screen with keys sees where Confirm goes.
/// Leave room for it: it draws outside the view's own bounds. It is drawn in
/// the [`SelectionStyle`](crate::SelectionStyle) in force, the ring unless
/// one is set: a fill goes behind the view, an outline over it.
///
/// ```rust
/// # use xpui::{Modifiers, Shape, Text};
/// # #[derive(Clone)]
/// # enum Msg { Open }
/// # xpui::testing::install();
/// Modifiers::<Msg>::padding(Text::new("Open"), 8)
///     .on_tap(Msg::Open)
///     .focus_ring()
///     .shape(Shape::Capsule);
/// ```
pub struct FocusRing<V> {
    child: V,
    shape: Shape,
    /// How far the mark may reach round the view.
    reach: Insets,
    focused: bool,
    reported: bool,
}

impl<V> FocusRing<V> {
    /// `child`, ringed in a rounded rectangle while it holds focus.
    pub(crate) fn new(child: V) -> Self {
        FocusRing {
            child,
            shape: Shape::Rounded(6),
            reach: AROUND,
            focused: false,
            reported: true,
        }
    }

    /// Whether the ring reports itself (`focus`) to tests: a component that
    /// reports its own focus says no.
    pub fn reported(mut self, reported: bool) -> Self {
        self.reported = reported;
        self
    }

    /// How far the mark may reach round the view, one inset per side, none
    /// more than 7: less on a side it must keep clear of, a line the view
    /// sits against. 7 on every side unless this is called.
    pub(crate) fn reach(mut self, reach: Insets) -> Self {
        self.reach = reach;
        self
    }

    /// The ring's shape, a rounded rectangle unless this is called.
    pub fn shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for FocusRing<V> {}
impl<V: Node<M>, M> Node<M> for FocusRing<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.child.size(),
        };
        if self.focused {
            mark_behind(bounds, self.shape, self.reach);
        }
        self.child.render(origin);
        if self.focused {
            if self.reported {
                crate::describe!("focus", bounds, "");
            }
            mark_over(bounds, self.shape, self.reach);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        self.child.interactions(origin, out);
        self.focused = out.focus_within(before);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for FocusRing<V> {}
impl<V: Node<M>, M> Element<M> for FocusRing<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

/// The focus ring around `bounds`, following `shape` outward, `reach` out
/// on each side: no more than 7, and less on a side kept clear of a line.
/// The corner grows with the ring's widest side, as a style's mark does.
pub(crate) fn draw_ring(bounds: Rect, shape: Shape, reach: Insets) {
    let ring = Rect::new(
        bounds.x() - reach.left,
        bounds.y() - reach.top,
        bounds.width() + reach.horizontal(),
        bounds.height() + reach.vertical(),
    );
    let shape = match shape {
        Shape::Rounded(radius) => Shape::Rounded(radius + OUTSET + WIDTH),
        other => other,
    };
    Renderer::stroke_shape(ring, shape, WIDTH, Ink::Black);
}
