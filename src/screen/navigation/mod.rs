//! A screen inside the navigation stack.

mod bar;

use alloc::boxed::Box;
use alloc::string::String;
pub(crate) use bar::link_back_arrow;

use self::bar::{Bar, RULE_GAP};
use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Hint, ScreenChrome, Theme, ThemeMetric, ValueMode};
use crate::layout::HStack;
use crate::layout::{CONTROL_SPACING, RING_REACH};
use crate::view::{InputMask, Interactions, Trigger, View};
use crate::widgets::{Paging, PushButton, Text};

/// The root view for a screen pushed onto the activity stack.
///
/// A bar, the content, and a line under it: the screen standards, built in.
///
/// The bar says where the reader is: on a root screen the bold title and a
/// [`detail`](NavigationScreen::detail); on one the navigator can go back
/// from, the [`BackArrow`](crate::BackArrow) and the title as one tap target
/// that acts as the Back key. A rule under the bar, on every screen unless
/// [`bar_rule`](NavigationScreen::bar_rule) turns it off, is touched by
/// nothing, focus rings included. A [`toolbar`](NavigationScreen::toolbar) adds up to
/// three buttons on its right. The content fills the content area, less the line under it:
/// [`hint`](NavigationScreen::hint) or [`footer`](NavigationScreen::footer).
///
/// The backend draws the button hints, all four `Hint::Standard` by default.
/// ```rust
/// # use xpui::{Hint, NavigationScreen, Text, vstack};
/// # xpui::testing::install();
/// # let (name, value) = ("Free space", "182 KB");
/// # let _: NavigationScreen<()> =
/// NavigationScreen::new(vstack![20; Text::new(name), Text::new(value)])
///     .title("Storage")                       // else the screen's own title
///     .detail("3 of 8")
///     .hints(Hint::Standard, Hint::text("Save"), Hint::None, Hint::None)
/// # ;
/// ```
pub struct NavigationScreen<M> {
    content: Box<dyn View<M>>,
    /// `None` defers to the activity's localized title.
    title: Option<String>,
    detail: Option<String>,
    /// `None` asks the navigator.
    back: Option<bool>,
    /// Whether a rule separates the bar from the content.
    ruled: bool,
    /// The buttons, as one row: boxed, so a screen without a toolbar links
    /// none of a button's code.
    toolbar: Option<Box<dyn View<M>>>,
    footer: Option<Box<dyn View<M>>>,
    /// Built when measured: the title can come from the navigator.
    bar: Option<Bar>,
    /// Whose page the bar shows, and the function that writes it, which only
    /// [`paging`](Self::paging) names, so a screen that never pages links
    /// none of it.
    paging: Option<(Paging, ShowPage)>,
    /// Drawn over the content, outside any scrolling it does.
    overlay: Option<Box<dyn View<M>>>,
    hints: [Hint; 4],
    measured: Size,
}

impl<M: 'static> NavigationScreen<M> {
    /// A page holding `content` between the header and the button hints.
    pub fn new(content: impl View<M> + 'static) -> Self {
        NavigationScreen {
            content: Box::new(content),
            title: None,
            detail: None,
            back: None,
            ruled: true,
            toolbar: None,
            footer: None,
            bar: None,
            paging: None,
            hints: [
                Hint::Standard,
                Hint::Standard,
                Hint::Standard,
                Hint::Standard,
            ],
            overlay: None,
            measured: Size::ZERO,
        }
    }

    /// Overrides the header title.
    ///
    /// Prefer the activity's own title, which is already translated; this is
    /// for titles computed at run time, such as a file name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A regular line beside the title on a root screen: a count, a state.
    ///
    /// A pushed screen shows only its title. It and [`paging`](Self::paging)
    /// share a place: whichever is set last is shown.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self.paging = None;
        self
    }

    /// Shows the page `paging` is on, as "2/5", where the detail goes, on a
    /// pushed screen too; nothing while there is one page.
    ///
    /// Pass the [`Paging`] the content's [`PagedView`](crate::PagedView)
    /// shares: the bar reads it as it paints, after the content is measured,
    /// so the count is this frame's, and a long title is cut short of room
    /// for it. It and [`detail`](Self::detail) share a place: whichever is
    /// set last is shown.
    pub fn paging(mut self, paging: Paging) -> Self {
        // The page stands in for the detail.
        self.detail = None;
        self.paging = Some((paging, show_page));
        self
    }

    /// Shows the back button, or not, whatever the navigator says.
    ///
    /// The navigator knows whether there is a screen to go back to; this is
    /// for a screen that knows better, such as one standing in for a root.
    pub fn back_button(mut self, shown: bool) -> Self {
        if shown {
            bar::link_back_arrow();
        }
        self.back = Some(shown);
        self
    }

    /// Draws the rule under the bar, or not. On by default, on every screen:
    /// on a 1-bit panel a title with nothing under it does not read as a
    /// title. Off, the content starts a control's spacing below the bar.
    pub fn bar_rule(mut self, shown: bool) -> Self {
        self.ruled = shown;
        self
    }

    /// Puts `buttons` on the right of the bar, in order: at most three, `?`
    /// last. Any past the third are dropped.
    ///
    /// They join the focus order after the content and the footer. They are
    /// drawn outlined, as the screen standards ask of the bar's actions: a
    /// [`Prominent`](crate::ButtonStyle::Prominent) one is drawn
    /// [`Bordered`](crate::ButtonStyle::Bordered). The one primary step of a
    /// screen belongs under the content.
    pub fn toolbar(mut self, buttons: impl IntoIterator<Item = PushButton<M>>) -> Self
    where
        M: Clone,
    {
        let row = buttons
            .into_iter()
            .take(3)
            .map(PushButton::outlined)
            .fold(HStack::controls(), HStack::push);
        self.toolbar = Some(Box::new(row));
        self
    }

    /// `view` as the one line under the content, centred.
    ///
    /// The content is given the content area less the footer's height and a
    /// gap.
    pub fn footer(mut self, view: impl View<M> + 'static) -> Self {
        self.footer = Some(Box::new(view));
        self
    }

    /// The most useful next thing to do, as the footer: centred small text.
    pub fn hint(self, text: impl Into<String>) -> Self {
        self.footer(Text::new(text).font(Font::ui_small()))
    }

    /// `view` over the whole screen, bar, content and hints alike: a dialog,
    /// typically.
    ///
    /// It is offered the whole panel and sits outside the content, so a
    /// scrolling view cannot clip it and it does not scroll away. Declared
    /// last, so a dialog that captures input leaves everything else on the
    /// screen dead while it is up. To lay a view over one view only, sized by
    /// it (a badge on an icon), use [`Modifiers::overlay`](crate::Modifiers::overlay).
    pub fn cover(mut self, view: impl View<M> + 'static) -> Self {
        self.overlay = Some(Box::new(view));
        self
    }

    /// [`cover`](NavigationScreen::cover), only when `when` holds.
    ///
    /// Saves a screen an `if` in `body`, where both branches would otherwise
    /// have to name the same type.
    pub fn cover_if(self, when: bool, view: impl View<M> + 'static) -> Self {
        if when { self.cover(view) } else { self }
    }

    /// Sets the four hints, given by meaning rather than by screen position.
    pub fn hints(mut self, back: Hint, confirm: Hint, previous: Hint, next: Hint) -> Self {
        self.hints = [back, confirm, previous, next];
        self
    }
}

impl<M: Clone + 'static> NavigationScreen<M> {
    /// The bar's title: the one given, or the screen's own.
    fn bar_title(&self) -> &str {
        match &self.title {
            Some(title) => title,
            None => ScreenChrome::screen_title(),
        }
    }

    /// Where the content, the footer and the toolbar go, as measured.
    fn places(&self) -> (Rect, Option<Point>, Option<Point>) {
        self.bar
            .as_ref()
            .map_or((Rect::default(), None, None), |bar| {
                (bar.places.content, bar.places.footer, bar.places.toolbar)
            })
    }
}

/// Draws a bar that shows the page a [`Paging`] is on: see [`show_page`].
type ShowPage = fn(&Paging, &Bar, &str, i32);

/// Draws `bar` with `title` and the page `paging` is on, as "2/5", the title
/// cut short of room for it beside a toolbar `trailing` wide; with one page,
/// the title alone.
fn show_page(paging: &Paging, bar: &Bar, title: &str, trailing: i32) {
    let (page, count) = paging.state();
    match count > 1 {
        true => bar.render_page(title, &crate::join!(page + 1, "/", count), trailing),
        false => bar.render(title, None),
    }
}

/// The area left in `content` and the footer's origin, for a footer
/// `footer` big: at the bottom of `content`, a control's spacing under what
/// is left, so a focus ring on either stays clear of the other.
fn areas(content: Rect, footer: Option<Size>) -> (Rect, Option<Point>) {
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

/// The theme's content area, kept clear of what is round it: a focus ring
/// on its last row stays [`RULE_GAP`] above the line over the button hints;
/// on its first row, [`RULE_GAP`] below the rule under a `ruled` bar, or a
/// control's spacing below a toolbar in an unruled one.
fn content_area(ruled: bool) -> Rect {
    let area = Theme::content_area();
    let band_bottom =
        Theme::metric(ThemeMetric::TopPadding) + Theme::metric(ThemeMetric::HeaderHeight);
    // The rule's row is the band's bottom plus `rule_y`'s reach.
    let clear = match ruled {
        true => band_bottom + RING_REACH + RULE_GAP + 1 + RULE_GAP + RING_REACH,
        false => band_bottom + CONTROL_SPACING,
    };
    let top = area.y().max(clear);
    let bottom = area.bottom() - RING_REACH - RULE_GAP;
    Rect::new(area.x(), top, area.width(), (bottom - top).max(0))
}

/// The band the bar sits in: across the content's width, under the top
/// padding, as tall as the theme's header.
fn band() -> Rect {
    let content = Theme::content_area();
    Rect::new(
        content.x(),
        Theme::metric(ThemeMetric::TopPadding),
        content.width(),
        Theme::metric(ThemeMetric::HeaderHeight),
    )
}

impl<M: Clone + 'static> View<M> for NavigationScreen<M> {
    fn measure(&mut self, available: Size) {
        let toolbar = self.toolbar.as_mut().map_or(0, |toolbar| {
            toolbar.measure(band().size);
            toolbar.size().width
        });
        let pushed = self
            .back
            .unwrap_or_else(|| crate::host::navigator().can_go_back());
        let detail = self.detail.as_deref();
        let mut bar = Bar::new(pushed, self.ruled, self.bar_title(), detail, toolbar);
        let footer = self.footer.as_mut().map(|footer| {
            footer.measure(bar.places.content.size);
            footer.size()
        });
        let content = bar.place_footer(footer);
        self.bar = Some(bar);
        self.content.measure(content);
        if let Some(overlay) = self.overlay.as_mut() {
            // The whole screen: a dialog centres itself on the panel, not on
            // the content band.
            overlay.measure(available);
        }
        self.measured = available;
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        if let Some(bar) = &self.bar {
            // A screen that pages draws its bar through the function only
            // `paging` names, so one that never pages links none of it.
            match &self.paging {
                Some((paging, show)) => {
                    let trailing = self
                        .toolbar
                        .as_ref()
                        .map_or(0, |toolbar| toolbar.size().width);
                    show(paging, bar, self.bar_title(), trailing);
                }
                None => bar.render(self.bar_title(), self.detail.as_deref()),
            }
        }
        let (content, footer, at) = self.places();
        if let (Some(toolbar), Some(at)) = (&self.toolbar, at) {
            toolbar.render(at);
        }

        // The footer before the content, so a dialog the content opens
        // covers it too.
        if let (Some(view), Some(at)) = (&self.footer, footer) {
            view.render(origin.offset(at.x, at.y));
        }
        self.content.render(origin.offset(content.x(), content.y()));

        // The screen said what these four keys do. While a value control has
        // the focus, two of them do something else, and the screen has no way
        // to know — so the runtime says so here rather than being asked.
        let (back, confirm) = match crate::host::value_mode() {
            ValueMode::None => (&self.hints[0], &self.hints[1]),
            ValueMode::Openable => (&self.hints[0], &Hint::Edit),
            ValueMode::Open => (&Hint::Cancel, &Hint::Done),
        };
        ScreenChrome::draw_button_hints(back, confirm, &self.hints[2], &self.hints[3]);

        // Last, so it covers the content and the hints alike.
        if let Some(overlay) = &self.overlay {
            overlay.render(origin);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        // Same places render uses. The content declares first, so it holds
        // the first focus stops; the toolbar follows.
        let (content, footer, toolbar_at) = self.places();
        self.content
            .interactions(origin.offset(content.x(), content.y()), out);
        // A dialog in the content captured input: the bar's own regions,
        // declared after it, would survive the capture and sit live under it.
        if !out.has_captured() {
            if let (Some(view), Some(at)) = (self.footer.as_mut(), footer) {
                view.interactions(origin.offset(at.x, at.y), out);
            }
            if let Some(area) = self.bar.as_ref().and_then(Bar::back_area) {
                out.declare(area, InputMask::TAP, Trigger::Back);
            }
            if let Some(at) = toolbar_at
                && let Some(toolbar) = self.toolbar.as_mut()
            {
                toolbar.interactions(at, out);
            }
        }

        // After the content: a capturing overlay discards what came before it.
        if let Some(overlay) = self.overlay.as_mut() {
            overlay.interactions(origin, out);
        }
    }
}

#[cfg(test)]
mod tests;
