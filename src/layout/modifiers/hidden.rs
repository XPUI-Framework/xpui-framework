//! A view that keeps its space but shows nothing.

use crate::geometry::{Point, Size};
use crate::view::{Interactions, View};

/// A view that, while hidden, keeps its place in the layout but draws and
/// declares nothing.
///
/// Built by [`hidden_if`](crate::Modifiers::hidden_if). Unlike leaving the
/// view out, nothing around it moves when it comes and goes, which on
/// e-paper is the difference between a repaint of one control and of the
/// whole row.
///
/// ```rust
/// # use xpui::{Modifiers, Text};
/// # xpui::testing::install();
/// # let solved = false;
/// Modifiers::<()>::hidden_if(Text::new("Solved!"), !solved);
/// ```
pub struct Hidden<V> {
    child: V,
    hidden: bool,
}

impl<V> Hidden<V> {
    /// `child`, hidden while `hidden` holds.
    pub fn new(child: V, hidden: bool) -> Self {
        Hidden { child, hidden }
    }
}

impl<V: View<M>, M> View<M> for Hidden<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        if !self.hidden {
            self.child.render(origin);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if !self.hidden {
            self.child.interactions(origin, out);
        }
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}
