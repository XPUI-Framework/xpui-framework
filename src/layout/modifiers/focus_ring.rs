//! A view marked while it holds the key focus.

use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::Shape;
use crate::view::{Interactions, Node, Stacking, View};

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

/// A view marked while something inside it holds the key focus.
///
/// Built by [`focus_ring`](crate::Modifiers::focus_ring). A finger never
/// sees it; a person walking the screen with keys sees where Confirm goes.
/// It is drawn in the [`SelectionStyle`](crate::SelectionStyle) in force,
/// the highlight unless one is set: a fill goes behind the view, an outline
/// over it. Leave room round the view: the ring, 3 pixels wide and 4
/// outside its bounds, draws there, and so does the fill round a view solid
/// in ink.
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
    ring: Ring,
}

/// Everything a [`FocusRing`] holds but its child: not generic, so the
/// marking round the child is linked once, not once per child type.
struct Ring {
    shape: Shape,
    /// How far the mark may reach round the view.
    reach: Insets,
    focused: bool,
    reported: bool,
    /// Whether the view covers its bounds in ink, so a fill goes round it.
    solid: bool,
}

impl Ring {
    /// The mark behind a focused view at `bounds`, before it paints.
    #[inline(never)]
    fn behind(&self, bounds: Rect) {
        if self.focused {
            mark_behind(bounds, self.shape, self.reach, self.solid);
        }
    }

    /// The mark over a focused view at `bounds`, after it paints.
    #[inline(never)]
    fn over(&self, bounds: Rect) {
        if self.focused {
            if self.reported {
                crate::describe!("focus", bounds, "");
            }
            mark_over(bounds, self.shape, self.reach);
        }
    }
}

impl<V> FocusRing<V> {
    /// `child`, marked in a rounded rectangle while it holds focus.
    pub(crate) fn new(child: V) -> Self {
        FocusRing {
            child,
            ring: Ring {
                shape: Shape::Rounded(6),
                reach: AROUND,
                focused: false,
                reported: true,
                solid: false,
            },
        }
    }

    /// Whether the view covers its bounds in ink, a prominent button's
    /// capsule: a fill behind it would not show, so it goes round it, as far
    /// as the ring would reach.
    pub(crate) fn solid(mut self, solid: bool) -> Self {
        self.ring.solid = solid;
        self
    }

    /// Whether the mark reports itself (`focus`) to tests: a component that
    /// reports its own focus says no.
    pub fn reported(mut self, reported: bool) -> Self {
        self.ring.reported = reported;
        self
    }

    /// How far the mark may reach round the view, one inset per side, none
    /// more than 7: less on a side it must keep clear of, a line the view
    /// sits against. 7 on every side unless this is called.
    pub(crate) fn reach(mut self, reach: Insets) -> Self {
        self.ring.reach = reach;
        self
    }

    /// The mark's shape, a rounded rectangle unless this is called.
    pub fn shape(mut self, shape: Shape) -> Self {
        self.ring.shape = shape;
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
        self.ring.behind(bounds);
        self.child.render(origin);
        self.ring.over(bounds);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        self.child.interactions(origin, out);
        self.ring.focused = out.focus_within(before);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for FocusRing<V> {
    crate::view::primitive!(M);
}
