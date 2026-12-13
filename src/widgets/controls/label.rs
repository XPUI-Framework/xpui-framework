//! An icon and a title, side by side or stacked.

use alloc::borrow::Cow;

use crate::host::{Font, IconRef, Renderer};
use crate::layout::{Alignment, HStack, Lent, Modifiers, VStack};
use crate::view::{AnyView, Either, View};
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
/// [`with_icon`](Label::with_icon) takes the icon as any view, at its own
/// size: an icon of the app's chrome, such as `xpui_chrome::icon::Book`, a
/// square one line tall, an [`Image`] or a [`Text`]. An app links only the
/// icons it names. [`new`](Label::new) asks the host for an icon by
/// [`IconRef`] at the title's line height, and an icon the host does not
/// ship measures zero and leaves the title alone; it reaches the host's
/// `draw_icon`, which links every icon the host draws.
///
/// ```rust
/// # use xpui::{IconRef, Label, LabelStyle, Text};
/// # xpui::testing::install();
/// # let book = IconRef::new(11);
/// # let _: Label<()> =
/// Label::with_icon("Library", Text::new("#"));
/// # let _: Label<()> =
/// Label::new(book, "Library").style(LabelStyle::Vertical);
/// # static SHELF: [u8; 3 * 24] = [0xff; 3 * 24];
/// # let _: Label<()> =
/// Label::image(xpui::Image::new(&SHELF, 24, 24), "Shelf");
/// ```
pub struct Label<'a, M> {
    /// The icon: any view, a host's [`Icon`] or the app's [`Image`]. Boxed,
    /// so a program that never asks the host for one never links its icons.
    icon: AnyView<'static, M>,
    /// Whether the icon measures anything: an icon the host does not ship,
    /// or a bitmap its bytes do not cover, takes no room and no gap. A view
    /// is taken as it measures, so it keeps the gap.
    shown: bool,
    title: Text<'a>,
    style: LabelStyle,
}

impl<'a, M: 'static> Label<'a, M> {
    /// `icon` beside `title`.
    pub fn new(icon: impl Into<IconRef>, title: impl Into<Cow<'a, str>>) -> Self {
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
    pub fn image(image: Image, title: impl Into<Cow<'a, str>>) -> Self {
        Label {
            shown: image.is_valid(),
            icon: image.boxed(),
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
        }
    }

    /// `icon` beside `title`, any view: SwiftUI's `Label(title:icon:)`.
    ///
    /// The icon takes the size it measures, a gap of a third of a line from
    /// the title, both centred on one line. An icon of the app's chrome is a
    /// square one line tall: `Label::with_icon("Library", xpui_chrome::icon::Book)`.
    pub fn with_icon(title: impl Into<Cow<'a, str>>, icon: impl View<M> + 'static) -> Self {
        Label {
            icon: icon.boxed(),
            shown: true,
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
        }
    }
}

impl<M> Label<'_, M> {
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

    /// The icon over the title, centred, or the title alone when there is
    /// no icon to show: [`LabelStyle::Vertical`]'s body, borrowing the icon
    /// and the title rather than taking them, for a bar that composes its
    /// cells again on every pass.
    pub(crate) fn stacked(&mut self) -> impl View<M> + '_
    where
        M: 'static,
    {
        let gap = Font::ui().line_height() / 3;
        let title = Lent(&mut self.title);
        match self.shown {
            true => Either::First(
                VStack::with_room(gap, 2)
                    .push(Lent(&mut self.icon))
                    .push(title)
                    .align(Alignment::Center),
            ),
            false => Either::Second(title),
        }
    }
}

impl<M: 'static> View<M> for Label<'_, M> {
    fn body(self) -> impl View<M> {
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
                HStack::with_room(gap, 2)
                    .push(icon)
                    .push(title.flexible())
                    .align(Alignment::Center),
            )),
            (LabelStyle::Vertical, true) => Either::Second(Either::Second(
                VStack::with_room(gap, 2)
                    .push(icon)
                    .push(title)
                    .align(Alignment::Center),
            )),
        }
    }
}
