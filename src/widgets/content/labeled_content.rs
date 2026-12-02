//! A title on the left and its value on the right.

use alloc::string::String;

use crate::geometry::{Point, Size};
use crate::view::View;
use crate::widgets::Text;

/// Between the title and the value.
const GAP: i32 = 8;

/// A title on the left and its value on the right, on one line: a setting's
/// state, a statistic, a file's size.
///
/// It takes the width it is offered. The value keeps its width, up to half
/// the line, and the title is cut with "…" to what is left.
///
/// ```rust
/// # use xpui::LabeledContent;
/// # xpui::testing::install();
/// LabeledContent::new("Pages read", "1,204");
/// ```
pub struct LabeledContent {
    title: Text,
    value: Text,
    measured: Size,
}

impl LabeledContent {
    /// `title`, then `value` against the trailing edge.
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        LabeledContent {
            title: Text::new(title),
            value: Text::new(value),
            measured: Size::ZERO,
        }
    }

    /// Changes the value's text: bold, small, grey, in its own font.
    pub fn value_style(mut self, style: impl FnOnce(Text) -> Text) -> Self {
        self.value = style(self.value);
        self
    }
}

impl<M> View<M> for LabeledContent {
    fn measure(&mut self, available: Size) {
        let width = available.width.max(0);
        View::<M>::measure(&mut self.value, Size::new(width / 2, available.height));
        let value = View::<M>::size(&self.value);
        let room = (width - value.width - GAP).max(0);
        View::<M>::measure(&mut self.title, Size::new(room, available.height));
        let height = value.height.max(View::<M>::size(&self.title).height);
        self.measured = Size::new(width, height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let middle = |height: i32| (self.measured.height - height) / 2;
        let title = View::<M>::size(&self.title);
        let value = View::<M>::size(&self.value);
        View::<M>::render(&self.title, origin.offset(0, middle(title.height)));
        let x = self.measured.width - value.width;
        View::<M>::render(&self.value, origin.offset(x, middle(value.height)));
    }
}
