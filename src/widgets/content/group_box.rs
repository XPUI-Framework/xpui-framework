//! A captioned box around other views.

use alloc::boxed::Box;
use alloc::string::String;

use super::{box_padding, caption_font, draw_box};
use crate::geometry::{Point, Rect, Size};
use crate::view::{Interactions, View};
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
pub struct GroupBox<M> {
    content: Box<dyn View<M>>,
    caption: Option<Text>,
    accessory: Option<Box<dyn View<M>>>,
    measured: Size,
}

impl<M> GroupBox<M> {
    /// A box captioned `caption`, holding `content`.
    pub fn new(caption: impl Into<String>, content: impl View<M> + 'static) -> Self {
        let caption: String = caption.into();
        GroupBox {
            content: Box::new(content),
            caption: (!caption.is_empty()).then(|| Text::new(caption).font(caption_font())),
            accessory: None,
            measured: Size::ZERO,
        }
    }

    /// `view` at the right of the caption.
    pub fn accessory(mut self, view: impl View<M> + 'static) -> Self {
        self.accessory = Some(Box::new(view));
        self
    }

    /// How tall the caption row is, or 0 without one.
    fn head(&self) -> i32 {
        let caption = self
            .caption
            .as_ref()
            .map_or(0, |c| View::<M>::size(c).height);
        let accessory = self.accessory.as_ref().map_or(0, |a| a.size().height);
        match caption.max(accessory) {
            0 => 0,
            tall => tall + box_padding() / 2,
        }
    }

    /// Where the content and the accessory go, in a box at `origin`.
    fn places(&self, origin: Point) -> (Point, Point) {
        let pad = box_padding();
        let accessory = self.accessory.as_ref().map_or(0, |a| a.size().width);
        (
            origin.offset(pad, pad + self.head()),
            origin.offset(self.measured.width - pad - accessory, pad),
        )
    }
}

impl<M> View<M> for GroupBox<M> {
    fn measure(&mut self, available: Size) {
        let pad = box_padding();
        let inner = Size::new((available.width - 2 * pad).max(0), available.height);
        let mut left = inner.width;
        if let Some(accessory) = self.accessory.as_mut() {
            accessory.measure(Size::new(inner.width / 2, inner.height));
            left -= accessory.size().width + pad;
        }
        if let Some(caption) = self.caption.as_mut() {
            View::<M>::measure(caption, Size::new(left.max(0), inner.height));
        }
        let head = self.head();
        let room = Size::new(inner.width, (inner.height - head - 2 * pad).max(0));
        self.content.measure(room);
        let height = 2 * pad + head + self.content.size().height;
        self.measured = Size::new(available.width.max(0), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!(
            "group",
            Rect {
                origin,
                size: self.measured
            },
            self.caption.as_ref().map_or("", |caption| caption.as_str())
        );
        draw_box(Rect {
            origin,
            size: self.measured,
        });
        let pad = box_padding();
        if let Some(caption) = &self.caption {
            View::<M>::render(caption, origin.offset(pad, pad));
        }
        let (content, accessory) = self.places(origin);
        if let Some(view) = &self.accessory {
            view.render(accessory);
        }
        self.content.render(content);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let (content, accessory) = self.places(origin);
        if let Some(view) = self.accessory.as_mut() {
            view.interactions(accessory, out);
        }
        self.content.interactions(content, out);
    }
}
