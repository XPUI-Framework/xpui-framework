//! A captioned box around other views.

use alloc::string::String;

use super::{box_padding, caption_font};
use crate::host::{Ink, Shape};
use crate::layout::{Alignment2D, HStack, Modifiers, Paint, Report, Spacer, VStack, ZStack};
use crate::view::{AnyElement, Element, View, ViewExt};
use crate::widgets::Text;

/// A box with a small caption, holding a group of views: a chart and what it
/// counts, a book and its progress.
///
/// It takes the width it is offered and is as tall as what it holds; boxes
/// side by side in an [`HStack`](crate::HStack) share the row when each is
/// [`flexible`](crate::Modifiers::flexible). An
/// empty caption leaves the box without one: the card. An
/// [`accessory`](GroupBox::accessory) sits at the right of the caption: a
/// count, a badge, a button.
///
/// ```rust
/// # use xpui::{GroupBox, ProgressView, Text, vstack};
/// # xpui::testing::install();
/// # let _: GroupBox<()> =
/// GroupBox::new("Reading Now", vstack![8; Text::new("Middlemarch"), ProgressView::percent(62)])
///     .accessory(Text::new("3 of 9"))
/// # ;
/// ```
pub struct GroupBox<'a, M> {
    content: AnyElement<'a, M>,
    caption: String,
    accessory: Option<AnyElement<'a, M>>,
}

impl<'a, M> GroupBox<'a, M> {
    /// A box captioned `caption`, holding `content`.
    pub fn new(caption: impl Into<String>, content: impl Element<M> + 'a) -> Self
    where
        M: 'static,
    {
        GroupBox {
            content: content.boxed(),
            caption: caption.into(),
            accessory: None,
        }
    }

    /// `view` at the right of the caption.
    pub fn accessory(mut self, view: impl Element<M> + 'a) -> Self
    where
        M: 'static,
    {
        self.accessory = Some(view.boxed());
        self
    }
}

impl<'a, M: 'static> View for GroupBox<'a, M> {
    type Message = M;

    /// The caption and the accessory along the top, the accessory at most
    /// half the width and the caption cut to what it leaves; the content
    /// under them; a rounded outline round it all, as wide as offered.
    fn body(self) -> impl Element<M> {
        let pad = box_padding();
        let report = Report::new("group", &self.caption);
        let shown = !self.caption.is_empty() || self.accessory.is_some();
        let caption = shown.then(|| {
            // The caption takes what the accessory and the gap leave, on the
            // leading edge of all of it, so the accessory ends the row.
            let caption =
                (!self.caption.is_empty()).then(|| Text::new(self.caption).font(caption_font()));
            ZStack::new()
                .align(Alignment2D::TOP_LEADING)
                .push(row())
                .push(caption)
                .flexible()
        });
        let accessory = self.accessory.map(|view| view.max_width_share(1, 2));
        let head = caption.map(|caption| HStack::new(pad).push(caption).push_some(accessory));
        let column = VStack::new(pad / 2)
            .push_some(head)
            .push(self.content.flexible())
            .padding(pad);
        ZStack::new()
            .align(Alignment2D::TOP_LEADING)
            .push(row())
            .push(column)
            .background(Shape::Rounded(pad / 2), Paint::Stroke(1, Ink::Black))
            .report(report)
    }
}

/// A row of no height as wide as it is offered: what makes the box, and the
/// caption's room, as wide as there is.
fn row<'a, M: 'static>() -> HStack<'a, M> {
    HStack::new(0).push(Spacer::new())
}
