//! A title on the left and its value on the right.

use alloc::borrow::Cow;

use crate::view::View;
use crate::widgets::Text;

/// Between the title and the value.
const GAP: i32 = 8;

/// A title on the left and its value on the right, on one line: a setting's
/// state, a statistic, a file's size.
///
/// It takes the width it is offered, and the title and the value share it
/// as an e-reader's rows do: each keeps its width while both fit; past that
/// the value keeps what it needs up to half the line, or all a short title
/// leaves, and the title is cut with "…" to what is left. A cut value keeps
/// twice the gap from its title, so the two never read as one phrase.
///
/// ```rust
/// # use xpui::LabeledContent;
/// # xpui::testing::install();
/// LabeledContent::new("Pages read", "1,204");
/// ```
pub struct LabeledContent<'a> {
    title: Text<'a>,
    value: Text<'a>,
}

impl<'a> LabeledContent<'a> {
    /// `title`, then `value` against the trailing edge.
    pub fn new(title: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        LabeledContent {
            title: Text::new(title),
            value: Text::new(value),
        }
    }

    /// Changes the value's text: bold, small, grey, in its own font.
    pub fn value_style(mut self, style: impl FnOnce(Text<'a>) -> Text<'a>) -> Self {
        self.value = style(self.value);
        self
    }
}

impl<M: 'static> View<M> for LabeledContent<'_> {
    fn body(self) -> impl View<M> {
        crate::layout::shared(self.title, self.value, GAP)
    }
}
