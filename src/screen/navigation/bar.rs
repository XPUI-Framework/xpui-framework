//! The bar a [`NavigationScreen`](super::NavigationScreen) leads with: where
//! the reader is on the left; the toolbar, placed by the screen, on the right.
//!
//! It keeps widths, not views: the title and detail are drawn straight from
//! the screen's own strings, so a frame copies nothing for them. A page
//! number is the one string it builds, as it paints.
//! Free of the message type, so every screen shares one copy of the code.

use crate::geometry::{Point, Rect, Size};
use alloc::borrow::Cow;

use crate::host::{Font, Ink, Input, Renderer, ScreenChrome, Theme, ThemeMetric};
use crate::layout::{CONTROL_SPACING, RING_REACH};
use crate::widgets::{BackArrow, Paging};

/// What draws the way back and tells the host where it is, once something
/// in the app can push a screen.
///
/// An app that never pushes one never shows the arrow, so it should not carry
/// its code: the calls that push ([`present`](crate::host::present),
/// [`App::push`](crate::App::push), [`back_button`](super::NavigationScreen::back_button))
/// link it here, and the bar draws through the pointer. Written and read from
/// the one thread that runs frames.
#[cfg(not(any(test, feature = "testing")))]
static mut ARROW: Option<&'static Arrow> = None;

/// The way back's code, linked as one.
struct Arrow {
    /// Draws the arrow in the square it is given, and notes the area a
    /// finger reaches it across.
    draw: fn(Rect, Rect),
    /// Tells the host where the way back is, once a paint is done.
    painted: fn(),
}

/// The way back, as the bar draws it on the installed host.
static LINKED: Arrow = Arrow {
    draw: arrow_on_host,
    painted: crate::host::back_button::painted,
};

/// Links the back arrow into the app, for the bar of any screen pushed later.
#[cfg(not(any(test, feature = "testing")))]
pub(crate) fn link_back_arrow() {
    // Safety: frames run on one thread, and nothing holds a reference to the
    // static: it is written and read by value.
    unsafe { ARROW = Some(&LINKED) }
}

/// Tests run on many threads and draw pushed screens without pushing them:
/// the arrow is always linked there.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn link_back_arrow() {}

#[cfg(not(any(test, feature = "testing")))]
fn back_arrow() -> Option<&'static Arrow> {
    // Safety: see `link_back_arrow`.
    unsafe { ARROW }
}

#[cfg(any(test, feature = "testing"))]
fn back_arrow() -> Option<&'static Arrow> {
    Some(&LINKED)
}

/// A paint is done: the host is told where the way back is now, in an app
/// that links it.
pub(crate) fn back_painted() {
    if let Some(arrow) = back_arrow() {
        (arrow.painted)();
    }
}

/// What draws the network's sign, once the app has said the network is in
/// use: an app that never does carries none of it. As [`ARROW`].
#[cfg(not(any(test, feature = "testing")))]
static mut SIGN: Option<fn(i32, u32)> = None;

/// Links `draw` into the app, for the bar to draw the network's sign with.
#[cfg(not(any(test, feature = "testing")))]
pub(crate) fn link_network_sign(draw: fn(i32, u32)) {
    // Safety: as `link_back_arrow`.
    unsafe { SIGN = Some(draw) }
}

/// Tests draw the sign whenever the network is in use: always linked there.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn link_network_sign(_draw: fn(i32, u32)) {}

#[cfg(not(any(test, feature = "testing")))]
fn network_sign() -> Option<fn(i32, u32)> {
    // Safety: see `link_back_arrow`.
    unsafe { SIGN }
}

#[cfg(any(test, feature = "testing"))]
fn network_sign() -> Option<fn(i32, u32)> {
    Some(crate::host::network::draw)
}

/// The arrow the bar draws in `square`, on the installed host, a finger
/// reaching the way back across `area`.
fn arrow_on_host(square: Rect, area: Rect) {
    BackArrow::draw_on_host(square, false);
    crate::host::back_button::drawn(area);
}

/// Between the arrow and the title, and before the toolbar.
///
/// This gap, the [`detail_gap`], the arrow's size (a line tall) and its
/// three 3-px strokes come from the screen standards (dessen's
/// `docs/writing-apps.md`), not from the theme. The bar's height and top do
/// come from the theme: a preset with a
/// `TopPadding` of 0 puts a toolbar button's focus ring partly above the
/// screen, where it is cut.
pub(super) const GAP: i32 = 8;

/// Between a title `title` wide and the detail (or the page) after it: two
/// spaces of the bar's face, as the screen standards write a bar
/// (`Shelf 1  3 of 7 plants`), so the two read as two parts, not one run of
/// words and digits. None after no title, so a bar without one starts its
/// detail where the title would.
fn detail_gap(title: i32, ui: Font) -> i32 {
    if title > 0 { ui.text_width("  ") } else { 0 }
}

/// How wide a title `title` wide is drawn in `room`, before a detail
/// `detail` wide: whole when both fit; else never past the room, and never
/// so wide that it leaves the detail less than half of it. The screen
/// standards write a bar as a bold label and its detail, so beside a toolbar
/// a long title is cut and the detail kept.
fn fit_title(title: i32, detail: Option<i32>, room: i32, ui: Font) -> i32 {
    let fitted = title.min(room).max(0);
    match detail {
        Some(detail) => {
            let beside = room - detail - detail_gap(fitted, ui);
            // Never less than nothing, however little the room.
            fitted.min(beside.max(room / 2)).max(0)
        }
        None => fitted,
    }
}

/// Clear space between the rule under the bar and anything drawn beside it:
/// the bar's own controls above, the content's below. Nothing touches it.
pub(super) const RULE_GAP: i32 = 2;

/// The bar, measured into a band `band` in size, drawn where the band's
/// layer places it.
pub(super) struct Bar {
    pub(super) band: Size,
    /// How wide the title and the detail may be together, with the way
    /// back: the band, less a toolbar and its gap.
    room: i32,
    /// Leads with the way back.
    pushed: bool,
    /// Has the rule underneath.
    ruled: bool,
    /// How wide the title and the detail are drawn.
    title: i32,
    detail: i32,
}

impl Bar {
    /// The bar for `title` and `detail` in the theme's band, in `room` of
    /// it, `ruled` underneath or not. A pushed bar
    /// shows no detail. An empty title, as a hidden one is, leaves the
    /// detail where the title would be.
    pub(super) fn new(
        pushed: bool,
        ruled: bool,
        title: &str,
        detail: Option<&str>,
        room: i32,
    ) -> Bar {
        let band = super::band();
        let ui = Font::ui();
        let arrow = if pushed { ui.line_height() + GAP } else { 0 };
        let detail = detail
            .filter(|_| !pushed)
            .map(|detail| ui.text_width(detail));
        let title = fit_title(ui.bold().text_width(title), detail, room - arrow, ui);
        let detail = detail.map_or(0, |detail| {
            detail.min(room - arrow - title - detail_gap(title, ui))
        });
        Bar {
            band: band.size,
            room,
            pushed,
            ruled,
            title,
            detail: detail.max(0),
        }
    }

    /// Draws the bar, with the same strings it was measured with.
    pub(super) fn render(&self, at: Point, title: &str, detail: Option<&str>) {
        let detail = detail.filter(|_| !self.pushed);
        self.describe(at, title, detail.unwrap_or(""));
        self.draw(at, title, self.title, detail, self.detail);
    }

    /// The band, its top-left corner at `at`.
    fn band(&self, at: Point) -> Rect {
        Rect {
            origin: at,
            size: self.band,
        }
    }

    /// Reports the bar: its title, empty when hidden, whether it is pushed,
    /// and its detail or page.
    #[cfg(feature = "inspect")]
    fn describe(&self, at: Point, title: &str, detail: &str) {
        crate::describe!("bar", self.band(at), title,
            "pushed" => crate::host::inspect::yes(self.pushed), "detail" => detail,
            "title" => if title.is_empty() { "hidden" } else { "shown" });
    }

    #[cfg(not(feature = "inspect"))]
    fn describe(&self, _: Point, _: &str, _: &str) {}

    /// Makes room for `page` where the detail goes, pushed or not: the
    /// title is cut short of it, and so is the way back, which ends where
    /// the title does.
    pub(super) fn fit_page(&mut self, page: &str) {
        let ui = Font::ui();
        let room = self.room;
        let arrow = if self.pushed {
            ui.line_height() + GAP
        } else {
            0
        };
        // Never past the toolbar, however narrow the band.
        let width = ui.text_width(page).min(room - arrow).max(0);
        self.title = self
            .title
            .min(room - arrow - width - detail_gap(self.title, ui))
            .max(0);
        self.detail = width;
    }

    /// Draws the bar with `page` where the detail goes, in the room
    /// [`fit_page`](Self::fit_page) made for it.
    pub(super) fn render_page(&self, at: Point, title: &str, page: &str) {
        self.describe(at, title, page);
        self.draw(at, title, self.title, Some(page), self.detail);
    }

    /// Draws the arrow when pushed, the rule when ruled, `title` `title_width` wide and
    /// `detail` `detail_width` wide after it.
    fn draw(
        &self,
        at: Point,
        title: &str,
        title_width: i32,
        detail: Option<&str>,
        detail_width: i32,
    ) {
        let ui = Font::ui();
        let line = ui.line_height();
        let band = self.band(at);
        let y = band.y() + (band.height() - line) / 2;
        let mut x = band.x();
        if self.pushed {
            // The arrow and the title are one way back, reported as the
            // button a `BackButton` is.
            let way_back = Rect::new(x, band.y(), line + GAP + title_width, band.height());
            crate::describe!("button", way_back, title, "role" => "back");
            if let Some(arrow) = back_arrow() {
                (arrow.draw)(Rect::new(x, y, line, line), bar_reach(way_back));
            }
            x += line + GAP;
        }
        if self.ruled {
            // The rule under the bar, edge to edge, clear of the toolbar.
            let rule = Rect::new(0, rule_y(band), Renderer::screen_size().width, 1);
            crate::describe!("rule", rule, "", "vertical" => "no", "full" => "yes");
            Renderer::fill_rect(rule, true);
        }
        Renderer::draw_truncated(Point::new(x, y), title, ui.bold(), title_width, Ink::Black);
        if let Some(detail) = detail {
            let at = Point::new(x + title_width + detail_gap(title_width, ui), y);
            Renderer::draw_truncated(at, detail, ui, detail_width, Ink::Black);
        }
    }

    /// Keeps where the network's sign goes, at the end of the room, for a
    /// call that blocks before the next paint, and draws it there while the
    /// network is in use: the room was measured without it then.
    pub(super) fn sign(&self, at: Point) {
        let step = crate::host::network::activity();
        let x = match step {
            Some(_) => at.x + self.room + GAP,
            None => at.x + self.room - crate::host::network::side(),
        };
        crate::host::network::keep(x);
        if let (Some(step), Some(draw)) = (step, network_sign()) {
            draw(x, step);
        }
    }

    /// Where a finger reaches the way back, on a pushed screen: the arrow
    /// and the title, as one target, as far as [`bar_reach`] takes it.
    pub(super) fn back_area(&self, at: Point) -> Option<Rect> {
        let line = Font::ui().line_height();
        let width = line + GAP + self.title;
        self.pushed
            .then(|| bar_reach(Rect::new(at.x, at.y, width, self.band.height)))
    }
}

/// Draws a bar that shows the page a [`Paging`] is on: see [`show_page`].
pub(super) type ShowPage = fn(&Paging, &Bar, Point, &str);

/// Makes room in a bar for the page a [`Paging`] is on: see [`fit_page`].
pub(super) type FitPage = fn(&Paging, &mut Bar);

/// Draws `bar` with `title` and the page `paging` is on, as "2/5", where
/// [`fit_page`] made room for it; with one page, the title alone.
pub(super) fn show_page(paging: &Paging, bar: &Bar, at: Point, title: &str) {
    let (page, count) = paging.state();
    match count > 1 {
        true => bar.render_page(at, title, &crate::join!(page + 1, "/", count)),
        false => bar.render(at, title, None),
    }
}

/// Cuts `bar`'s title short of room for the page `paging` is on, when there
/// is more than one page.
pub(super) fn fit_page(paging: &Paging, bar: &mut Bar) {
    let (page, count) = paging.state();
    if count > 1 {
        bar.fit_page(&crate::join!(page + 1, "/", count));
    }
}

/// Where a finger reaches a control the bar drew at `drawn`, on a board with
/// a touchscreen: the whole strip from the panel's top edge down to the
/// rule, and half the spacing between toolbar buttons either side, so
/// neighbours meet; from the band's left edge, where the way back starts, out
/// to the panel's. Every toolbar button's reach is as large as the next's,
/// so focus that follows one to its place finds its neighbour. On a board
/// without one, nothing taps: what it drew.
pub(crate) fn bar_reach(drawn: Rect) -> Rect {
    if !Input::has_touchscreen() {
        return drawn;
    }
    let band = band();
    let side = CONTROL_SPACING / 2;
    let left = match drawn.x() <= band.x() {
        true => 0,
        false => drawn.x() - side,
    };
    let right = drawn.right() + side;
    Rect::exact(left, 0, right - left, rule_y(band))
}

/// Where the rule under a bar in `band` is drawn: [`RULE_GAP`] below the
/// focus ring of a toolbar button, which reaches out of the band.
pub(super) fn rule_y(band: Rect) -> i32 {
    band.bottom() + RING_REACH + RULE_GAP
}

#[cfg(test)]
mod tests;

/// The bar's title: `title`, or the screen's own; none unless `titled`.
/// Free of the message type, so every screen shares one copy.
pub(super) fn shown_title<'a>(title: &'a Option<Cow<'_, str>>, titled: bool) -> &'a str {
    match title {
        _ if !titled => "",
        Some(title) => title,
        None => ScreenChrome::screen_title(),
    }
}

/// The band the bar sits in: across the content's width, under the top
/// padding, as tall as the theme's header.
pub(super) fn band() -> Rect {
    let content = Theme::content_area();
    Rect::new(
        content.x(),
        Theme::metric(ThemeMetric::TopPadding),
        content.width(),
        Theme::metric(ThemeMetric::HeaderHeight),
    )
}
