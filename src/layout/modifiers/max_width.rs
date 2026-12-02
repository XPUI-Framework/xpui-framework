//! A cap on the width a view is offered.

use crate::geometry::{Point, Size};
use crate::view::{Interactions, View};

/// A view offered no more than a given width, however much there is.
///
/// Built by [`max_width`](crate::Modifiers::max_width). For a column of text
/// on a wide panel, where a line running the whole width is hard to read.
///
/// ```rust
/// # use xpui::{Modifiers, Text};
/// # xpui::testing::install();
/// Modifiers::<()>::max_width(Text::new("A paragraph of rules.").wrap(), 480);
/// ```
pub struct MaxWidth<V> {
    child: V,
    width: i32,
}

impl<V> MaxWidth<V> {
    /// `child`, offered at most `width` pixels across.
    pub fn new(child: V, width: i32) -> Self {
        MaxWidth {
            child,
            width: width.max(0),
        }
    }
}

impl<V: View<M>, M> View<M> for MaxWidth<V> {
    fn measure(&mut self, available: Size) {
        self.child
            .measure(Size::new(available.width.min(self.width), available.height));
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}
