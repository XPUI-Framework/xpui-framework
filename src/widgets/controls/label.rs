//! An icon and a title, side by side or stacked.

use alloc::string::String;

use crate::geometry::{Point, Size};
use crate::host::{Font, IconRef};
use crate::view::View;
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
/// Label::new(book, "Library");
/// Label::new(book, "Library").style(LabelStyle::Vertical);
/// # static SHELF: [u8; 3 * 24] = [0xff; 3 * 24];
/// Label::image(xpui::Image::new(&SHELF, 24, 24), "Shelf");
/// ```
pub struct Label {
    icon: Glyph,
    title: Text,
    style: LabelStyle,
    measured: Size,
}

impl Label {
    /// `icon` beside `title`.
    pub fn new(icon: impl Into<IconRef>, title: impl Into<String>) -> Self {
        Label {
            icon: Glyph::Host(Icon::new(icon).size(Font::ui().line_height())),
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
            measured: Size::ZERO,
        }
    }

    /// `image` beside `title`: an app's own bitmap as the icon.
    pub fn image(image: Image, title: impl Into<String>) -> Self {
        Label {
            icon: Glyph::Image(image),
            title: Text::new(title),
            style: LabelStyle::TitleAndIcon,
            measured: Size::ZERO,
        }
    }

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

    fn gap(&self) -> i32 {
        Font::ui().line_height() / 3
    }

    /// The icon's and the title's places, or `None` for a part not shown.
    fn places(&self, origin: Point) -> (Option<Point>, Option<Point>) {
        let icon = self.icon.size();
        let title = View::<()>::size(&self.title);
        let size = self.measured;
        let middle = |height: i32| (size.height - height) / 2;
        let centre = |width: i32| (size.width - width) / 2;
        match self.style {
            LabelStyle::IconOnly => (Some(origin), None),
            LabelStyle::TitleOnly => (None, Some(origin)),
            LabelStyle::TitleAndIcon => (
                Some(origin.offset(0, middle(icon.height))),
                Some(origin.offset(
                    icon.width + if icon.width > 0 { self.gap() } else { 0 },
                    middle(title.height),
                )),
            ),
            LabelStyle::Vertical => (
                Some(origin.offset(centre(icon.width), 0)),
                Some(origin.offset(
                    centre(title.width),
                    icon.height + if icon.height > 0 { self.gap() } else { 0 },
                )),
            ),
        }
    }
}

impl<M> View<M> for Label {
    fn measure(&mut self, available: Size) {
        self.icon.measure(available);
        let icon = self.icon.size();
        let gap = if icon.width > 0 { self.gap() } else { 0 };
        let beside = Size::new(
            (available.width - icon.width - gap).max(0),
            available.height,
        );
        let title_room = if self.style == LabelStyle::TitleAndIcon {
            beside
        } else {
            available
        };
        View::<M>::measure(&mut self.title, title_room);
        let title = View::<M>::size(&self.title);
        self.measured = match self.style {
            LabelStyle::IconOnly => icon,
            LabelStyle::TitleOnly => title,
            LabelStyle::TitleAndIcon => Size::new(
                icon.width + gap + title.width,
                icon.height.max(title.height),
            ),
            LabelStyle::Vertical => {
                let gap = if icon.height > 0 { self.gap() } else { 0 };
                Size::new(
                    icon.width.max(title.width),
                    icon.height + gap + title.height,
                )
            }
        };
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let (icon, title) = self.places(origin);
        if let Some(at) = icon {
            self.icon.render(at);
        }
        if let Some(at) = title {
            View::<M>::render(&self.title, at);
        }
    }
}

/// A label's icon: one the host ships, or the app's own bitmap.
enum Glyph {
    Host(Icon),
    Image(Image),
}

impl Glyph {
    fn measure(&mut self, available: Size) {
        match self {
            Glyph::Host(icon) => View::<()>::measure(icon, available),
            Glyph::Image(image) => View::<()>::measure(image, available),
        }
    }

    fn size(&self) -> Size {
        match self {
            Glyph::Host(icon) => View::<()>::size(icon),
            Glyph::Image(image) => View::<()>::size(image),
        }
    }

    fn render(&self, at: Point) {
        match self {
            Glyph::Host(icon) => View::<()>::render(icon, at),
            Glyph::Image(image) => View::<()>::render(image, at),
        }
    }
}
