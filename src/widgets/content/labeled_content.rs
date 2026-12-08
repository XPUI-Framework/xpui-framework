//! A title on the left and its value on the right.

use alloc::string::String;
use core::marker::PhantomData;

use crate::layout::{Alignment, HStack, Modifiers};
use crate::view::{Element, View};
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
/// LabeledContent::<()>::new("Pages read", "1,204");
/// ```
pub struct LabeledContent<M> {
    title: Text,
    value: Text,
    message: PhantomData<fn() -> M>,
}

impl<M> LabeledContent<M> {
    /// `title`, then `value` against the trailing edge.
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        LabeledContent {
            title: Text::new(title),
            value: Text::new(value),
            message: PhantomData,
        }
    }

    /// Changes the value's text: bold, small, grey, in its own font.
    pub fn value_style(mut self, style: impl FnOnce(Text) -> Text) -> Self {
        self.value = style(self.value);
        self
    }
}

impl<M: 'static> View for LabeledContent<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        // The value keeps its width, up to half the line; the title fills
        // what is left and is cut to it. On a line too narrow for the gap,
        // the gap is given up and the value stays on the trailing edge.
        HStack::new(GAP)
            .align(Alignment::Center)
            .push(Modifiers::<M>::fill_width(self.title, Alignment::Start))
            .push(Modifiers::<M>::max_width_share(self.value, 1, 2))
            .compressible(Alignment::End)
    }
}
