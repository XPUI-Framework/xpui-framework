//! The line under a [`NavigationScreen`]'s content: a hint or a footer, and
//! when the hint shows.

use alloc::boxed::Box;
use alloc::string::String;

use super::NavigationScreen;
use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Input, Theme, ThemeMetric};
use crate::layout::CONTROL_SPACING;
use crate::view::{Element, Interactions, Node};
use crate::widgets::Text;

/// When a [`NavigationScreen`]'s [`hint`](NavigationScreen::hint), the line
/// under its content, shows.
///
/// Set per screen with [`hint_mode`](NavigationScreen::hint_mode), before or
/// after the hint: a root screen can go without a standing hint and still
/// answer a reader who taps and hits nothing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum HintMode {
    /// Always. The default.
    #[default]
    Always,
    /// Only after a tap that lands on nothing, until the next tap, key or
    /// swipe that does something. Its line is kept free meanwhile, so
    /// nothing moves when it comes and goes. On a device without a
    /// touchscreen, always.
    AfterStrayTap,
    /// Never, and no line is kept for it.
    Hidden,
}

impl<'a, M: 'static> NavigationScreen<'a, M> {
    /// `view` as the one line under the content, centred, always shown: it
    /// takes the place of any [`hint`](Self::hint).
    ///
    /// The content is given the content area less the footer's height and a
    /// gap.
    pub fn footer(mut self, view: impl Element<M> + 'a) -> Self {
        self.line().second = Some(Box::new(Element::lower(view)));
        self
    }

    /// The most useful next thing to do, as the line under the content:
    /// centred text, small unless [`hint_font`](Self::hint_font) says
    /// otherwise, shown as [`hint_mode`](Self::hint_mode) says.
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        let font = self.hint_font.unwrap_or_else(Font::ui_small);
        self.hint = Some(Box::new(Text::new(text).font(font)));
        // Only a hint names the code that shows one, so a screen without
        // links none of it.
        self.hint_line.get_or_insert(always::<M>);
        self
    }

    /// The hint in `font`, for a screen where the small face gets lost:
    /// [`Font::ui`] or [`Font::title`].
    pub fn hint_font(mut self, font: Font) -> Self {
        self.hint_font = Some(font);
        if let Some(hint) = self.hint.as_mut() {
            hint.set_font(font);
        }
        self
    }

    /// When the hint shows: always unless this says otherwise. A
    /// [`footer`](Self::footer) always shows.
    pub fn hint_mode(mut self, mode: HintMode) -> Self {
        // Only this names the other modes' code, so a screen that never
        // calls it links none of it.
        self.hint_line = Some(match mode {
            HintMode::Always => always::<M>,
            HintMode::AfterStrayTap => after_stray_tap::<M>,
            HintMode::Hidden => hidden::<M>,
        });
        self
    }

    /// Keeps the line under the content at least a button tall, the hint
    /// at its bottom, so a hint that gives way to a button's
    /// [`footer`](Self::footer) as the state changes moves nothing.
    pub fn keep_button_room(mut self) -> Self {
        // The bar's height, which is a button's.
        self.line().tall = Theme::metric(ThemeMetric::HeaderHeight);
        self
    }
}

/// Makes a screen's hint the line under its content, as its mode says,
/// unless a footer takes its place: called as the screen is measured.
pub(super) type HintLine<M> = fn(&mut NavigationScreen<'_, M>);

impl<'a, M> NavigationScreen<'a, M> {
    /// The hint, if still there and no footer is given, made the line under
    /// the content by `line`.
    #[inline(always)]
    fn settle_hint(&mut self, line: impl FnOnce(Box<Text>) -> Option<Box<dyn Node<M> + 'a>>) {
        if self.line().second.is_none()
            && let Some(text) = self.hint.take()
        {
            self.line().second = line(text);
        }
    }
}

/// The hint as it is, always shown.
fn always<M: 'static>(screen: &mut NavigationScreen<'_, M>) {
    screen.settle_hint(|text| Some(text));
}

/// No line at all: the hint is left unused.
fn hidden<M>(_: &mut NavigationScreen<'_, M>) {}

/// The hint shown only after a tap on nothing, its line kept meanwhile; on a
/// device without a touchscreen, where no tap comes, always.
fn after_stray_tap<M: 'static>(screen: &mut NavigationScreen<'_, M>) {
    screen.settle_hint(|text| match Input::has_touchscreen() {
        true => Some(Box::new(AfterStrayTap {
            text: *text,
            waiting: true,
        })),
        false => Some(text),
    });
}

/// A hint shown only after a tap on nothing, its line kept meanwhile.
struct AfterStrayTap {
    text: Text,
    /// No tap on nothing has come, as the walk before painting found.
    waiting: bool,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for AfterStrayTap {}
impl<M> Node<M> for AfterStrayTap {
    fn measure(&mut self, available: Size) {
        Node::<M>::measure(&mut self.text, available);
    }

    fn size(&self) -> Size {
        Node::<M>::size(&self.text)
    }

    fn render(&self, origin: Point) {
        crate::describe!("hint", Rect { origin, size: Node::<M>::size(&self.text) }, "",
            "mode" => "after-stray-tap", "shown" => crate::host::inspect::yes(!self.waiting));
        if !self.waiting {
            Node::<M>::render(&self.text, origin);
        }
    }

    fn interactions(&mut self, _: Point, out: &mut Interactions<M>) {
        out.watch_stray_taps();
        self.waiting = !out.stray_tap();
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for AfterStrayTap {}
impl<M> Element<M> for AfterStrayTap {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

impl<'a, M> NavigationScreen<'a, M> {
    /// The size the content of a screen with the bar and its rule is given,
    /// as the screen will measure it: for content laid out before the screen
    /// is built, such as how many rows a page holds.
    pub fn content_size() -> Size {
        super::content_area(true).size
    }

    /// [`content_size`](Self::content_size) over `footer`, measured as the
    /// screen will measure it.
    pub fn content_size_over(footer: impl Element<M>) -> Size {
        let content = super::content_area(true);
        let mut footer = Element::lower(footer);
        footer.measure(content.size);
        areas(content, Some(footer.size())).0.size
    }
}

/// The area left in `content` and the footer's origin, for a footer
/// `footer` big: at the bottom of `content`, a control's spacing under what
/// is left, so a focus ring on either stays clear of the other.
#[inline(always)]
pub(super) fn areas(content: Rect, footer: Option<Size>) -> (Rect, Option<Point>) {
    let Some(size) = footer else {
        return (content, None);
    };
    let gap = Theme::metric(ThemeMetric::VerticalSpacing).max(CONTROL_SPACING);
    let height = (content.height() - size.height - gap).max(0);
    let at = Point::new(
        content.x() + (content.width() - size.width) / 2,
        content.bottom() - size.height,
    );
    (
        Rect::new(content.x(), content.y(), content.width(), height),
        Some(at),
    )
}

#[cfg(test)]
mod tests;
