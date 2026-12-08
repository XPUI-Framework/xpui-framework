//! A view that draws its own mark for the key focus: the raw state, for art
//! no style describes.

use crate::geometry::{Point, Rect, Size};
use crate::view::{Element, Interactions, Node, Stacking};
use crate::widgets::Pen;

/// A view that hands whether something inside it holds the key focus to a
/// drawing of its own, over the view, every time it paints.
///
/// Built by [`focus_mark`](crate::Modifiers::focus_mark). For game art whose
/// selection no [`SelectionStyle`](crate::SelectionStyle) describes: a dot in
/// a cell, a thicker outline on a die. A screen never sees focus, so this is
/// where a mark learns it; a [`Grid`](crate::Grid) cell learns the grid's
/// cursor from [`GridCell::selected`](crate::GridCell::selected) instead.
///
/// ```rust
/// # use xpui::{Ink, Modifiers, Pen, Rect, Shape, Text};
/// # xpui::testing::install();
/// Modifiers::<u8>::frame(Text::new("4"), 60, 60)
///     .on_tap(4)
///     .focus_mark(|pen: &Pen, bounds: Rect, focused: bool| {
///         if focused {
///             let (x, y) = (bounds.x() + bounds.width() / 2, bounds.y() + bounds.height() / 2);
///             pen.fill(Rect::new(x - 4, y - 4, 8, 8), Shape::Rect, Ink::Black);
///         }
///     });
/// ```
pub struct FocusMark<V, F> {
    child: V,
    draw: F,
    focused: bool,
}

impl<V, F: Fn(&Pen, Rect, bool)> FocusMark<V, F> {
    /// `child`, then `draw(bounds, focused)` over it.
    pub(crate) fn new(child: V, draw: F) -> Self {
        FocusMark {
            child,
            draw,
            focused: false,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M, F: Fn(&Pen, Rect, bool)> crate::view::engine::ANode<M> for FocusMark<V, F> {}
impl<V: Node<M>, M, F: Fn(&Pen, Rect, bool)> Node<M> for FocusMark<V, F> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        let bounds = Rect {
            origin,
            size: self.child.size(),
        };
        if self.focused {
            crate::describe!("focus", bounds, "", "mark" => "own");
        }
        (self.draw)(&Pen::new(), bounds, self.focused);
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
impl<V: Node<M>, M, F: Fn(&Pen, Rect, bool)> crate::view::engine::AnElement<M> for FocusMark<V, F> {}
impl<V: Node<M>, M, F: Fn(&Pen, Rect, bool)> Element<M> for FocusMark<V, F> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
