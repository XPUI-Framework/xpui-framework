//! The lines under a [`NavigationScreen`]'s content: a footer, a hint under
//! it, and when the hint shows.

use alloc::borrow::Cow;
use alloc::boxed::Box;

use super::NavigationScreen;
use crate::geometry::{Point, Size};
use crate::host::{Font, Input, Theme, ThemeMetric};
use crate::layout::layer::Footer;
use crate::layout::layer::over;
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};
use crate::widgets::Text;

/// When a [`NavigationScreen`]'s [`hint`](NavigationScreen::hint), the bottom
/// line under its content, shows.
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
    /// `view` as the line under the content, centred, always shown, with
    /// any [`hint`](Self::hint) under it.
    ///
    /// The content is given the content area less the footer's height and a
    /// gap, and the hint's and another gap when the hint keeps a line.
    pub fn footer(mut self, view: impl View<M> + 'a) -> Self {
        self.line().second = Some(Node::into_box(View::lower(view, Seal)));
        self
    }

    /// The most useful next thing to do, as the bottom line, under the
    /// content and any [`footer`](Self::footer):
    /// centred text, small unless [`hint_font`](Self::hint_font) says
    /// otherwise, shown as [`hint_mode`](Self::hint_mode) says.
    pub fn hint(mut self, text: impl Into<Cow<'a, str>>) -> Self {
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

    /// Keeps a button's room for the [`footer`](Self::footer), above the
    /// hint, whether one is given or not, so a footer that comes and goes
    /// as the state changes moves nothing.
    pub fn keep_button_room(mut self) -> Self {
        // The bar's height, which is a button's.
        self.line().tall = Theme::metric(ThemeMetric::HeaderHeight);
        self
    }
}

/// Makes a screen's hint the bottom line, as its mode says: called as the
/// screen is measured.
pub(super) type HintLine<M> = fn(&mut NavigationScreen<'_, M>);

/// The content, the footer under it, and the hint under both.
pub(super) type Lines<'a, M> = Footer<super::Child<'a, M>, super::Child<'a, M>>;

/// `content` with no footer and no hint yet.
pub(super) fn lines<M>(content: super::Child<'_, M>) -> Lines<'_, M> {
    Footer {
        gap: 0,
        tall: 0,
        child: content,
        second: None,
        second_at: Point::ORIGIN,
        under: None,
        under_at: Point::ORIGIN,
    }
}

impl<'a, M> NavigationScreen<'a, M> {
    /// The hint, if still there, made the bottom line by `line`.
    #[inline(always)]
    fn settle_hint(&mut self, line: impl FnOnce(Box<Text<'a>>) -> Option<Box<dyn Node<M> + 'a>>) {
        if let Some(text) = self.hint.take() {
            self.line().under = line(text);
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
struct AfterStrayTap<'a> {
    text: Text<'a>,
    /// No tap on nothing has come, as the walk before painting found.
    waiting: bool,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for AfterStrayTap<'_> {}
impl<M> Node<M> for AfterStrayTap<'_> {
    fn measure(&mut self, available: Size) {
        Node::<M>::measure(&mut self.text, available);
    }

    fn size(&self) -> Size {
        Node::<M>::size(&self.text)
    }

    fn render(&self, origin: Point) {
        crate::describe!("hint", crate::geometry::Rect { origin, size: Node::<M>::size(&self.text) }, "",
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

impl<M> View<M> for AfterStrayTap<'_> {
    crate::view::primitive!(M);
}

impl<'a, M> NavigationScreen<'a, M> {
    /// The size the content of a screen with the bar and its rule is given,
    /// as the screen will measure it: for content laid out before the screen
    /// is built, such as how many rows a page holds.
    pub fn content_size() -> Size {
        super::content_area(true).size
    }

    /// [`content_size`](Self::content_size) over `footer`, measured as the
    /// screen will measure it, with no more room kept for the line than the
    /// footer's own height: on a screen without a hint.
    pub fn content_size_over(footer: impl View<M>) -> Size {
        let content = Self::content_size();
        let mut footer = View::lower(footer, Seal);
        footer.measure(content);
        // By the screen's own layer for the line under its content.
        over(content, footer.size(), super::line_gap(), 0).0
    }
}

#[cfg(test)]
mod tests;
