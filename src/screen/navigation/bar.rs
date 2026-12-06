//! The bar a [`NavigationScreen`](super::NavigationScreen) leads with: where
//! the reader is on the left; the toolbar, placed by the screen, on the right.
//!
//! It keeps widths, not views: the title and detail are drawn straight from
//! the screen's own strings, so a frame copies nothing for them. A page
//! number is the one string it builds, as it paints.
//! Free of the message type, so every screen shares one copy of the code.

use crate::geometry::{Point, Rect, Size};
use crate::host::text_layout::draw_truncated;
use crate::host::{Font, Ink, Renderer};
use crate::layout::{RING_REACH, touch_area};
use crate::widgets::BackArrow;

/// What draws the way back, once something in the app can push a screen.
///
/// An app that never pushes one never shows the arrow, so it should not carry
/// its code: the calls that push ([`present`](crate::host::present),
/// [`App::push`](crate::App::push), [`back_button`](super::NavigationScreen::back_button))
/// link it here, and the bar draws through the pointer. Written and read from
/// the one thread that runs frames.
#[cfg(not(any(test, feature = "testing")))]
static mut ARROW: Option<fn(Rect)> = None;

/// Links the back arrow into the app, for the bar of any screen pushed later.
#[cfg(not(any(test, feature = "testing")))]
pub(crate) fn link_back_arrow() {
    // Safety: frames run on one thread, and nothing holds a reference to the
    // static: it is written and read by value.
    unsafe { ARROW = Some(BackArrow::draw) }
}

/// Tests run on many threads and draw pushed screens without pushing them:
/// the arrow is always linked there.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn link_back_arrow() {}

#[cfg(not(any(test, feature = "testing")))]
fn back_arrow() -> Option<fn(Rect)> {
    // Safety: see `link_back_arrow`.
    unsafe { ARROW }
}

#[cfg(any(test, feature = "testing"))]
fn back_arrow() -> Option<fn(Rect)> {
    Some(BackArrow::draw)
}

/// Between the arrow and the title, and between the title and the detail
/// or the toolbar.
pub(super) const GAP: i32 = 8;

/// Clear space between the rule under the bar and anything drawn beside it:
/// the bar's own controls above, the content's below. Nothing touches it.
pub(super) const RULE_GAP: i32 = 2;

/// Where a screen's parts go.
#[derive(Default)]
pub(super) struct Places {
    pub(super) content: Rect,
    pub(super) footer: Option<Point>,
    pub(super) toolbar: Option<Point>,
}

/// The bar, measured into `band`.
pub(super) struct Bar {
    pub(super) band: Rect,
    /// Where the content, the footer and the toolbar go: worked out once,
    /// when measured.
    pub(super) places: Places,
    /// Leads with the way back.
    pushed: bool,
    /// Has the rule underneath.
    ruled: bool,
    /// How wide the title and the detail are drawn.
    title: i32,
    detail: i32,
}

impl Bar {
    /// The bar for `title` and `detail` in the theme's band, around a
    /// toolbar `trailing` wide, `ruled` underneath or not. A pushed bar
    /// shows no detail.
    ///
    /// Out of line: inlined into each screen type's runtime it costs more.
    #[inline(never)]
    pub(super) fn new(
        pushed: bool,
        ruled: bool,
        title: &str,
        detail: Option<&str>,
        trailing: i32,
    ) -> Bar {
        let band = super::band();
        let ui = Font::ui();
        let room = band.width() - if trailing > 0 { trailing + GAP } else { 0 };
        let arrow = if pushed { ui.line_height() + GAP } else { 0 };
        let title = ui.bold().text_width(title).min(room - arrow).max(0);
        let detail = match detail {
            Some(detail) if !pushed => ui.text_width(detail).min(room - title - GAP),
            _ => 0,
        };
        let toolbar = (trailing > 0).then(|| Point::new(band.right() - trailing, band.y()));
        Bar {
            band,
            places: Places {
                content: super::content_area(ruled),
                footer: None,
                toolbar,
            },
            pushed,
            ruled,
            title,
            detail: detail.max(0),
        }
    }

    /// Draws the bar, with the same strings it was measured with.
    pub(super) fn render(&self, title: &str, detail: Option<&str>) {
        let detail = detail.filter(|_| !self.pushed);
        crate::describe!("bar", self.band, title, "pushed" => crate::host::inspect::yes(self.pushed),
            "detail" => detail.unwrap_or(""));
        self.draw(title, self.title, detail, self.detail);
    }

    /// Draws the bar with `page` where the detail goes, pushed or not, the
    /// title cut short of room for it, beside a toolbar `trailing` wide.
    pub(super) fn render_page(&self, title: &str, page: &str, trailing: i32) {
        crate::describe!("bar", self.band, title, "pushed" => crate::host::inspect::yes(self.pushed), "detail" => page);
        let ui = Font::ui();
        let room = self.band.width() - if trailing > 0 { trailing + GAP } else { 0 };
        let arrow = if self.pushed {
            ui.line_height() + GAP
        } else {
            0
        };
        // Never past the toolbar, however narrow the band.
        let width = ui.text_width(page).min(room - arrow).max(0);
        let cut = self.title.min(room - arrow - width - GAP).max(0);
        self.draw(title, cut, Some(page), width);
    }

    /// Draws the arrow when pushed, the rule when ruled, `title` `title_width` wide and
    /// `detail` `detail_width` wide after it.
    fn draw(&self, title: &str, title_width: i32, detail: Option<&str>, detail_width: i32) {
        let ui = Font::ui();
        let line = ui.line_height();
        let y = self.band.y() + (self.band.height() - line) / 2;
        let mut x = self.band.x();
        if self.pushed {
            if let Some(draw) = back_arrow() {
                draw(Rect::new(x, y, line, line));
            }
            x += line + GAP;
        }
        if self.ruled {
            // The rule under the bar, edge to edge, clear of the toolbar.
            let width = Renderer::screen_size().width;
            Renderer::fill_rect(Rect::new(0, rule_y(self.band), width, 1), true);
        }
        draw_truncated(Point::new(x, y), title, ui.bold(), title_width, Ink::Black);
        if let Some(detail) = detail {
            let at = Point::new(x + title_width + GAP, y);
            draw_truncated(at, detail, ui, detail_width, Ink::Black);
        }
    }

    /// Makes room for a footer `footer` big under the content, and returns
    /// the size left for the content.
    pub(super) fn place_footer(&mut self, footer: Option<Size>) -> Size {
        let (content, at) = super::areas(self.places.content, footer);
        self.places.content = content;
        self.places.footer = at;
        content.size
    }

    /// Where a finger reaches the way back, on a pushed screen: the arrow
    /// and the title, as one target.
    pub(super) fn back_area(&self) -> Option<Rect> {
        let line = Font::ui().line_height();
        let (x, y) = (self.band.x(), self.band.y());
        let width = line + GAP + self.title;
        self.pushed
            .then(|| touch_area(Rect::new(x, y, width, self.band.height())))
    }
}

/// Where the rule under a bar in `band` is drawn: [`RULE_GAP`] below the
/// focus ring of a toolbar button, which reaches out of the band.
pub(super) fn rule_y(band: Rect) -> i32 {
    band.bottom() + RING_REACH + RULE_GAP
}
