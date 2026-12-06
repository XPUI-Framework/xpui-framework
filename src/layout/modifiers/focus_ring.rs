//! A ring around a view while it holds the key focus.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Interactions, View};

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
/// Leave room for it: it draws outside the view's own bounds.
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
    focused: bool,
}

impl<V> FocusRing<V> {
    /// `child`, ringed in a rounded rectangle while it holds focus.
    pub fn new(child: V) -> Self {
        FocusRing {
            child,
            shape: Shape::Rounded(6),
            focused: false,
        }
    }

    /// The ring's shape, a rounded rectangle unless this is called.
    pub fn shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }
}

impl<V: View<M>, M> View<M> for FocusRing<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        if self.focused {
            crate::describe!(
                "focus",
                Rect {
                    origin,
                    size: self.child.size()
                },
                ""
            );
            draw_ring(
                Rect {
                    origin,
                    size: self.child.size(),
                },
                self.shape,
            );
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        self.child.interactions(origin, out);
        self.focused = out.focus_within(before);
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}

/// The focus ring around `bounds`, following `shape` outward.
pub(crate) fn draw_ring(bounds: Rect, shape: Shape) {
    let ring = Rect::new(
        bounds.x() - OUTSET - WIDTH,
        bounds.y() - OUTSET - WIDTH,
        bounds.width() + 2 * (OUTSET + WIDTH),
        bounds.height() + 2 * (OUTSET + WIDTH),
    );
    let shape = match shape {
        Shape::Rounded(radius) => Shape::Rounded(radius + OUTSET + WIDTH),
        other => other,
    };
    Renderer::stroke_shape(ring, shape, WIDTH, Ink::Black);
}
