//! An icon and a title, side by side or stacked.

use alloc::string::String;

use crate::host::{Font, IconRef, Renderer};
use crate::layout::{Alignment, HStack, Modifiers, VStack};
use crate::view::{AnyElement, Either, Element, View, ViewExt};
use crate::widgets::{Icon, Image, Text};

/// Which parts of a [`Label`] show, and how they sit.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum LabelStyle {
    /// The icon, then the title beside it.
    #[default]
    TitleAndIcon,
    /// The icon alone.
    IconOnly,
    /// The title alone.
    TitleOnly,
    /// The icon over the title, centred: a tab, a toolbar item.
    Vertical,
}

/// An icon and a title, as one view.
///
/// The icon is asked for at the title's line height, so the two read as one
/// line. An icon the host does not ship measures zero and the title stands
/// alone. An app's own bitmap can stand in for the icon, at its own size,
/// with [`image`](Label::image).
///
/// ```rust
/// # use xpui::{IconRef, Label, LabelStyle};
/// # xpui::testing::install();
/// # let book = IconRef::new(11);
/// # let _: Label<()> =
/// Label::new(book, "Library");
/// # let _: Label<()> =
/// Label::new(book, "Library").style(LabelStyle::Vertical);
/// # static SHELF: [u8; 3 * 24] = [0xff; 3 * 24];
/// # let _: Label<()> =
/// Label::image(xpui::Image::new(&SHELF, 24, 24), "Shelf");
/// ```
pub struct Label<M> {
    /// The icon: a host's [`Icon`] or the app's [`Image`]. Boxed, so a
    /// program that only ever shows images never links the host's icons.
    icon: AnyElement<'static, M>,
    /// Whether the icon measures anything: an icon the host does not ship,
    /// or a bitmap its bytes do not cover, takes no room and no gap.
    shown: bool,
    title: Text,
    style: LabelStyle,
}

impl<M: 'static> Label<M> {
    /// `icon` beside `title`.
    pub fn new(icon: impl Into<IconRef>, title: impl Into<String>) -> Self {
        let icon = IconRef {
            size: Font::ui().line_height(),
            ..icon.into()
        };
        Label {
            icon: Icon::new(icon).boxed(),
            shown: Renderer::icon_size(icon) > 0,
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
        }
    }

    /// `image` beside `title`: an app's own bitmap as the icon.
    pub fn image(image: Image, title: impl Into<String>) -> Self {
        Label {
            shown: image.is_valid(),
            icon: image.boxed(),
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
        }
    }
}

impl<M> Label<M> {
    /// Sets the title's font, for a container that styles its labels.
    pub(crate) fn title_font(mut self, font: Font) -> Self {
        self.title = self.title.font(font);
        self
    }

    /// Shows the parts `style` names.
    pub fn style(mut self, style: LabelStyle) -> Self {
        self.style = style;
        self
    }
}

impl<M: 'static> View for Label<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        let gap = Font::ui().line_height() / 3;
        let Label {
            icon,
            shown,
            title,
            style,
        } = self;
        match (style, shown) {
            (LabelStyle::IconOnly, _) => Either::First(Either::First(icon)),
            (LabelStyle::TitleOnly, _) | (_, false) => Either::First(Either::Second(title)),
            (LabelStyle::TitleAndIcon, true) => Either::Second(Either::First(
                HStack::new(gap)
                    .push(icon)
                    .push(title.flexible())
                    .align(Alignment::Center),
            )),
            (LabelStyle::Vertical, true) => Either::Second(Either::Second(
                VStack::new(gap)
                    .push(icon)
                    .push(title)
                    .align(Alignment::Center),
            )),
        }
    }
}
