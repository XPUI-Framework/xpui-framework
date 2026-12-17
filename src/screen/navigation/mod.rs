//! A screen inside the navigation stack.

mod bar;
mod chrome;
mod hint;

use alloc::borrow::Cow;
use alloc::boxed::Box;
pub(crate) use bar::{back_painted, bar_reach, link_back_arrow, link_network_sign};
pub use hint::HintMode;
use hint::{HintLine, Lines};

use self::bar::{GAP, RULE_GAP, band, fit_page, show_page};
use self::chrome::{BarLine, Hints};
use crate::geometry::{Point, Rect};
use crate::host::{Font, Hint, Theme, ThemeMetric};
use crate::layout::layer::{Area, Behind, Over, Place, Trailing};
use crate::layout::{CONTROL_SPACING, HStack, RING_REACH};
use crate::view::engine::Seal;
use crate::view::{Node, View};
use crate::widgets::popup::sealed::{Bar, Cancel};
use crate::widgets::{BarButton, Paging, Popup, Text};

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
/// three glyph buttons on its right; [`bar_title`](NavigationScreen::bar_title) hides the title.
/// The content fills the content area, less the lines under it: a [`footer`](NavigationScreen::footer),
/// and a [`hint`](NavigationScreen::hint) under that, shown as [`hint_mode`](NavigationScreen::hint_mode) says.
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
///     .button_hints(Hint::Standard, Hint::text("Save"), Hint::None, Hint::None)
/// # ;
/// ```
pub struct NavigationScreen<'a, M> {
    /// The content, the bar and the settings they are laid out by, held as
    /// the layers that place them, so a screen lowers to itself: nothing is
    /// moved or boxed again on each frame.
    layers: Layers<'a, M>,
    /// The hint, until measured into the line under the content.
    hint: Option<Box<Text<'a>>>,
    /// The hint's font, for one given later: `None` for the small face.
    hint_font: Option<Font>,
    /// Makes the hint's line as its mode says: named only by
    /// [`hint`](Self::hint) and [`hint_mode`](Self::hint_mode).
    hint_line: Option<HintLine<M>>,
}

/// A view a screen holds, erased.
type Child<'a, M> = Box<dyn Node<M> + 'a>;

/// What a screen is laid out from, outermost first: the cover over
/// everything; the button hints; and the bar, a toolbar on its right,
/// behind the content, the lines under it below.
type Layers<'a, M> = Over<
    Over<
        Behind<
            Place<ContentArea, Lines<'a, M>>,
            Place<Band, Trailing<BarLine<'a>, Child<'a, M>, GAP>>,
        >,
        Hints,
    >,
    Option<Child<'a, M>>,
>;

impl<'a, M: 'static> NavigationScreen<'a, M> {
    /// A page holding `content` between the header and the button hints.
    pub fn new(content: impl View<M> + 'a) -> Self {
        Self::holding(Node::into_box(View::lower(content, Seal)))
    }

    /// [`new`](Self::new)'s body, one copy whatever the content's type.
    #[inline(never)]
    fn holding(content: Child<'a, M>) -> Self {
        let line = hint::lines(content);
        let bar = Trailing {
            child: BarLine {
                back: None,
                ruled: true,
                titled: true,
                title: None,
                detail: None,
                paging: None,
                bar: None,
            },
            second: None,
            second_x: 0,
        };
        let screen = Behind {
            child: Place {
                area: ContentArea { ruled: true },
                child: line,
                at: Point::ORIGIN,
            },
            second: Place {
                area: Band,
                child: bar,
                at: Point::ORIGIN,
            },
        };
        let hints = [
            Hint::Standard,
            Hint::Standard,
            Hint::Standard,
            Hint::Standard,
        ];
        NavigationScreen {
            layers: Over {
                child: Over {
                    child: screen,
                    second: Hints(hints),
                },
                // Last, so it covers the content and the hints alike, and a
                // dialog in it centres on the panel, not on the content band.
                second: None,
            },
            hint: None,
            hint_font: None,
            hint_line: None,
        }
    }

    /// Overrides the header title.
    ///
    /// Prefer the activity's own title, which is already translated; this is
    /// for titles computed at run time, such as a file name.
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.bar().title = Some(title.into());
        self
    }

    /// A regular line beside the title on a root screen: a count, a state.
    ///
    /// A pushed screen shows only its title. It and [`paging`](Self::paging)
    /// share a place: whichever is set last is shown.
    pub fn detail(mut self, detail: impl Into<Cow<'a, str>>) -> Self {
        let bar = self.bar();
        bar.detail = Some(detail.into());
        bar.paging = None;
        self
    }

    /// Shows the page `paging` is on, as "2/5", where the detail goes, on a
    /// pushed screen too; nothing while there is one page.
    ///
    /// Pass the [`Paging`] the content's [`PagedView`](crate::PagedView)
    /// shares: the bar reads it once the content is measured,
    /// so the count is this frame's, and a long title is cut short of room
    /// for it. It and [`detail`](Self::detail) share a place: whichever is
    /// set last is shown.
    pub fn paging(mut self, paging: Paging) -> Self {
        // The page stands in for the detail.
        let bar = self.bar();
        bar.detail = None;
        bar.paging = Some((paging, show_page, fit_page));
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
        self.bar().back = Some(shown);
        self
    }

    /// Draws the rule under the bar, or not. On by default, on every screen:
    /// on a 1-bit panel a title with nothing under it does not read as a
    /// title. Off, the content starts a control's spacing below the bar.
    pub fn bar_rule(mut self, shown: bool) -> Self {
        self.bar().ruled = shown;
        self.layers.child.child.child.area.ruled = shown;
        self
    }

    /// Shows the title in the bar, or not. On by default. Off, the bar keeps
    /// the rest (the way back, the rule, the toolbar) and the detail, or the
    /// page, stands where the title would: a launcher's bar, say, that shows
    /// only the time.
    ///
    /// The screen keeps its [`title`](crate::Screen::title) for a host that
    /// lists screens, and a [`title`](Self::title) given before or after
    /// this; only the bar leaves it out.
    pub fn bar_title(mut self, shown: bool) -> Self {
        self.bar().titled = shown;
        self
    }

    /// Puts `buttons` on the right of the bar, in order: at most three
    /// [`BarButton`]s, small glyphs, with [`BarButton::help`] last.
    ///
    /// The bar is never crowded, so nothing in it is ever dropped: a long
    /// title is cut instead. A fourth button does not compile; a text action
    /// goes in the screen's body, as does the one primary step of a screen.
    /// They join the focus order after the content and the footer; a button
    /// [`shown`](BarButton::shown) `false` takes no room.
    ///
    /// ```compile_fail,E0080
    /// # use xpui::{BarButton, NavigationScreen, Text};
    /// # xpui::testing::install();
    /// // "a bar holds at most three buttons: put the rest in the screen's body"
    /// let _ = NavigationScreen::new(Text::new("x")).toolbar([
    ///     BarButton::help(1), BarButton::help(2), BarButton::help(3), BarButton::help(4),
    /// ]);
    /// ```
    pub fn toolbar<const COUNT: usize>(mut self, buttons: [BarButton<'a, M>; COUNT]) -> Self
    where
        M: Clone,
    {
        const {
            assert!(
                COUNT <= 3,
                "a bar holds at most three buttons: put the rest in the screen's body"
            );
        }
        #[cfg(any(test, feature = "testing"))]
        help_is_last(&buttons);
        self.set_toolbar(&mut buttons.map(Some));
        self
    }

    /// [`toolbar`](Self::toolbar)'s body, one copy whatever the count: the
    /// buttons shown, in order, in a row on the right of the bar.
    #[inline(never)]
    fn set_toolbar(&mut self, buttons: &mut [Option<BarButton<'a, M>>])
    where
        M: Clone,
    {
        let mut row = HStack::controls();
        for slot in buttons {
            if let Some(button) = slot.take().filter(|button| button.shown) {
                row = row.push(button);
            }
        }
        self.layers.child.child.second.child.second = Some(Box::new(row));
    }

    /// `view` over the whole screen, bar, content and hints alike: a dialog,
    /// typically.
    ///
    /// It is offered the whole panel and sits outside the content, so a
    /// scrolling view cannot clip it and it does not scroll away. Declared
    /// last, so a dialog that captures input leaves everything else on the
    /// screen dead while it is up. To lay a view over one view only, sized by
    /// it (a badge on an icon), use [`Modifiers::overlay`](crate::Modifiers::overlay).
    pub fn cover(mut self, view: impl View<M> + 'a) -> Self {
        self.layers.second = Some(Node::into_box(View::lower(view, Seal)));
        self
    }

    /// [`cover`](NavigationScreen::cover), only when `when` holds.
    ///
    /// Saves a screen an `if` in `body`, where both branches would otherwise
    /// have to name the same type.
    pub fn cover_if(self, when: bool, view: impl View<M> + 'a) -> Self {
        if when { self.cover(view) } else { self }
    }

    /// Draws `popup` over the screen while it is `Some`: a short message
    /// the screen's state puts up, as SwiftUI's `.sheet(item:)` takes an
    /// optional.
    ///
    /// It takes the [`cover`](Self::cover)'s place while it shows, and input
    /// only for a [`cancel`](Popup::cancel) button. `None` leaves the cover
    /// as it was. For one drawn before `update` blocks, [`Popup::show`].
    pub fn popup<Progress, Stop>(mut self, popup: Option<Popup<'a, Progress, Stop>>) -> Self
    where
        Progress: Bar + 'a,
        Stop: Cancel<M> + 'a,
    {
        if let Some(popup) = popup {
            self.layers.second = Some(Box::new(popup.laid_out()));
        }
        self
    }

    /// Sets the four hints, given by meaning rather than by screen position.
    pub fn button_hints(mut self, back: Hint, confirm: Hint, previous: Hint, next: Hint) -> Self {
        self.layers.child.second = Hints([back, confirm, previous, next]);
        self
    }
}

/// The theme's content area, kept clear of what is round it: a focus ring
/// on its last row stays [`RULE_GAP`] above the line over the button hints;
/// on its first row, [`RULE_GAP`] below the rule under a `ruled` bar, or a
/// control's spacing below a toolbar in an unruled one.
/// The content area: under the bar, and under its rule when `ruled`.
struct ContentArea {
    ruled: bool,
}

impl Area for ContentArea {
    fn rect(&self) -> Rect {
        content_area(self.ruled)
    }
}

/// The band the bar is drawn in.
struct Band;

impl Area for Band {
    fn rect(&self) -> Rect {
        band()
    }
}

pub(crate) fn content_area(ruled: bool) -> Rect {
    let area = Theme::content_area();
    let band_bottom =
        Theme::metric(ThemeMetric::TopPadding) + Theme::metric(ThemeMetric::HeaderHeight);
    // The rule's row is the band's bottom plus `rule_y`'s reach.
    let clear = match ruled {
        true => band_bottom + RING_REACH + RULE_GAP + 1 + RULE_GAP + RING_REACH,
        false => band_bottom + CONTROL_SPACING,
    };
    let top = area.y().max(clear);
    // Lifted on every screen, one with nothing focusable too: whether a ring
    // will be drawn is not known here. The theme's ContentBottom may already
    // leave a gap above the hints (fui's leaves its VerticalSpacing), so the
    // space under the content differs between backends.
    let bottom = area.bottom() - RING_REACH - RULE_GAP;
    Rect::new(area.x(), top, area.width(), (bottom - top).max(0))
}

impl<'a, M> NavigationScreen<'a, M> {
    /// The bar's settings.
    fn bar(&mut self) -> &mut BarLine<'a> {
        &mut self.layers.child.child.second.child.child
    }

    /// The content and the footer, and the hint under them.
    fn line(&mut self) -> &mut Lines<'a, M> {
        &mut self.layers.child.child.child.child
    }
}

/// The content in the content area, the line under it below; the bar behind
/// them, measured after the content and stepping aside while it holds a
/// dialog; the button hints; and the cover over everything.
impl<'a, M> View<M> for NavigationScreen<'a, M> {
    fn body(mut self) -> impl View<M> {
        // The hint becomes the bottom line here, where every setting is in.
        if let Some(settle) = self.hint_line {
            settle(&mut self);
        }
        self.line().gap = line_gap();
        self.layers
    }
}

/// Checks, in tests, that a toolbar's `?` comes last, as the screen
/// standards place it, so a misplaced one fails the app's own tests.
#[cfg(any(test, feature = "testing"))]
fn help_is_last<M>(buttons: &[BarButton<'_, M>]) {
    let last = buttons.len().saturating_sub(1);
    let misplaced = buttons
        .iter()
        .enumerate()
        .any(|(index, button)| button.is_help() && index != last);
    assert!(
        !misplaced,
        "the toolbar's `BarButton::help` goes last: move it after the other buttons"
    );
}

/// Between the content and the footer, and between the footer and the hint.
fn line_gap() -> i32 {
    Theme::metric(ThemeMetric::VerticalSpacing).max(CONTROL_SPACING)
}

#[cfg(test)]
mod tests;
