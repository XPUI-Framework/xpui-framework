//! A captioned box around other views.

use alloc::borrow::Cow;

use super::{BoxStyle, box_padding, caption_font};
use crate::host::Shape;
use crate::layout::{Alignment2D, Description, HStack, Modifiers, Paint, Spacer, VStack, ZStack};
use crate::view::{AnyView, View};
use crate::widgets::Text;

/// A box with a small caption, holding a group of views: a chart and what it
/// counts, a book and its progress.
///
/// It takes the width it is offered and is as tall as what it holds; boxes
/// side by side in an [`HStack`](crate::HStack) share the row when each is
/// [`flexible`](crate::Modifiers::flexible). An
/// empty caption leaves the box without one: the card. An
/// [`accessory`](GroupBox::accessory) sits at the right of the caption: a
/// count, a badge, a button. Its outline is the theme's unless a
/// [`box_style`](GroupBox::box_style) says otherwise.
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
    content: AnyView<'a, M>,
    caption: Cow<'a, str>,
    accessory: Option<AnyView<'a, M>>,
    style: BoxStyle,
}

impl<'a, M> GroupBox<'a, M> {
    /// A box captioned `caption`, holding `content`.
    pub fn new(caption: impl Into<Cow<'a, str>>, content: impl View<M> + 'a) -> Self
    where
        M: 'static,
    {
        GroupBox {
            content: content.boxed(),
            caption: caption.into(),
            accessory: None,
            style: BoxStyle::themed(),
        }
    }

    /// `view` at the right of the caption.
    pub fn accessory(mut self, view: impl View<M> + 'a) -> Self
    where
        M: 'static,
    {
        self.accessory = Some(view.boxed());
        self
    }

    /// Outlines the box in `style` rather than as the theme does.
    ///
    /// ```rust
    /// # use xpui::{BoxStyle, GroupBox, Text};
    /// # xpui::testing::install();
    /// # let _: GroupBox<()> =
    /// GroupBox::new("Most read", Text::new("Middlemarch")).box_style(BoxStyle::themed().radius(8))
    /// # ;
    /// ```
    pub fn box_style(mut self, style: BoxStyle) -> Self {
        self.style = style;
        self
    }
}

impl<'a, M: 'static> View<M> for GroupBox<'a, M> {
    /// The caption and the accessory along the top, the accessory at most
    /// half the width and the caption cut to what it leaves; the content
    /// under them; a rounded outline round it all, as wide as offered.
    fn body(self) -> impl View<M> {
        let pad = box_padding();
        let (width, ink) = self.style.outline();
        let corner = Shape::Rounded(self.style.corner(pad));
        let report = Description::new("group", &self.caption);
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
        let accessory = self.accessory.map(crate::layout::half_width);
        let head = caption.map(|caption| HStack::new(pad).push(caption).push(accessory));
        let column = VStack::new(pad / 2)
            .push(head)
            .push(self.content.flexible())
            .padding(pad);
        ZStack::new()
            .align(Alignment2D::TOP_LEADING)
            .push(row())
            .push(column)
            .background(corner, Paint::Stroke(width, ink))
            .describe(report)
    }
}

/// A row of no height as wide as it is offered: what makes the box, and the
/// caption's room, as wide as there is.
fn row<'a, M: 'static>() -> HStack<'a, M> {
    HStack::new(0).push(Spacer::new())
}
