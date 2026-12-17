//! A short message over the screen while work blocks it, as an e-reader's
//! own popup: "Downloading", and how far it has got.

use alloc::borrow::Cow;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::{Alignment, Alignment2D};
use crate::view::{Interactions, Node};
use crate::widgets::Text;
use sealed::Bar;

mod bar;
mod cancel;
mod shown;

pub use cancel::Cancelling;
pub use shown::ShownPopup;
pub(crate) use shown::{is_up, painting};

/// Across, between the panel's edge and the message.
const MARGIN_X: i32 = 16;

/// Across, both margins and both rims.
const EDGES: i32 = 2 * (MARGIN_X + RIM);

/// Down, above and below the message.
const MARGIN_Y: i32 = 12;

/// The paper round the panel, so it stands off whatever it is over.
const RIM: i32 = 2;

/// The panel's corners, inside the rim.
const RADIUS: i32 = 6;

/// How far down the screen [`Alignment2D::TOP`] puts the panel's top, in
/// thousandths of its height: where an e-reader's own popup goes, clear of
/// the bar at every size.
const TOP_PER_MILLE: i32 = 165;

/// How tall the progress bar is.
const BAR: i32 = 4;

/// A short message over the screen while work blocks it: "Downloading",
/// "Opening Standard Ebooks".
///
/// A solid panel sized to its one line, in light text, with a rim of paper
/// round it, as an e-reader's own popup looks. By default it is centred
/// across the screen, its top 16.5 % of the way down, and never over the
/// bar; [`align`](Popup::align) moves it. A message wider than the content
/// is cut with "…". [`progress`](Popup::progress) adds a bar under it. It
/// takes no input unless it has a [`cancel`](Popup::cancel) button.
///
/// Two ways to put it up. [`show`](Popup::show) draws it at once over what
/// the panel shows, before `update` blocks, and the screen painted after
/// `update` clears it. [`NavigationScreen::popup`](crate::NavigationScreen::popup)
/// draws it as part of the screen while the screen's state says so.
///
/// ```rust
/// # use xpui::Popup;
/// # xpui::testing::install();
/// # fn download() {}
/// let popup = Popup::new("Downloading").show();
/// download(); // the work that blocks, with the popup on the panel
/// popup.hide();
/// ```
pub struct Popup<'a, Progress = (), Cancel = ()> {
    message: Cow<'a, str>,
    alignment: Alignment2D,
    /// The share done, in percent; `()` with no bar.
    progress: Progress,
    /// The way to stop the work; `()` with none.
    cancel: Cancel,
}

impl<'a> Popup<'a> {
    /// A popup saying `message`, on one line.
    pub fn new(message: impl Into<Cow<'a, str>>) -> Self {
        Popup {
            message: message.into(),
            alignment: Alignment2D::TOP,
            progress: (),
            cancel: (),
        }
    }
}

impl<'a, Progress: Bar, Cancel> Popup<'a, Progress, Cancel> {
    /// Where it sits in the screen's content, as an overlay's
    /// [`align`](crate::modified::Overlay::align): [`Alignment2D::CENTER`] in the
    /// middle, [`Alignment2D::BOTTOM`] at the foot.
    ///
    /// [`Alignment2D::TOP`], the default, puts its top where an e-reader's
    /// own popup goes, 16.5 % of the way down the screen, or lower when the bar reaches
    /// further: always in the content, under the bar's rule.
    ///
    /// ```rust
    /// # use xpui::{Alignment2D, Popup};
    /// # xpui::testing::install();
    /// Popup::new("Saving").align(Alignment2D::CENTER);
    /// ```
    pub fn align(mut self, alignment: Alignment2D) -> Self {
        self.alignment = alignment;
        self
    }

    /// A bar under the message, `percent` of it filled: as SwiftUI's
    /// `ProgressView(value:)`, in the popup's margin.
    ///
    /// As wide as the message, in paper on the panel's ink: its whole track
    /// outlined a pixel wide, and the share filled. Past 100 it is full. A
    /// popup without it links none of the bar's drawing.
    ///
    /// ```rust
    /// # use xpui::Popup;
    /// # xpui::testing::install();
    /// let mut popup = Popup::new("Downloading").progress(0).show();
    /// popup.progress(42); // the popup alone drawn again, and refreshed
    /// popup.hide();
    /// ```
    pub fn progress(self, percent: u32) -> Popup<'a, u32, Cancel> {
        Popup {
            message: self.message,
            alignment: self.alignment,
            progress: percent.min(100),
            cancel: self.cancel,
        }
    }

    /// The popup as a node: its message as a [`Text`], to measure and draw.
    pub(crate) fn laid_out(self) -> Drawn<'a, Progress, Cancel> {
        Drawn {
            text: Text::new(self.message).foreground(Ink::White),
            alignment: self.alignment,
            progress: self.progress,
            cancel: self.cancel,
        }
    }
}

impl<'a, Progress: Bar> Popup<'a, Progress> {
    /// A button under the message saying `label`, that sends `message`: a
    /// way to stop the work, as an alert's `Button(role: .cancel)` in
    /// SwiftUI. Back sends it too.
    ///
    /// The popup then takes the screen's input while it is up, as a dialog
    /// does: the button holds the focus, marked in the highlight whatever
    /// the app's selection style, as a ring would not show on the panel's
    /// ink, and a tap outside it does nothing, so a stray one never stops
    /// the work. It is for a
    /// popup the screen's state puts up, through
    /// [`NavigationScreen::popup`](crate::NavigationScreen::popup): one that
    /// [`show`](Popup::show) draws cannot have it, as nothing reads input
    /// while `update` blocks.
    ///
    /// ```rust
    /// # use xpui::Popup;
    /// # #[derive(Clone)]
    /// # enum Msg { Stop }
    /// # xpui::testing::install();
    /// let popup = Popup::new("Downloading").progress(42).cancel("Cancel", Msg::Stop);
    /// # let _ = popup;
    /// ```
    pub fn cancel<M>(
        self,
        label: impl Into<Cow<'a, str>>,
        message: M,
    ) -> Popup<'a, Progress, Cancelling<'a, M>> {
        Popup {
            message: self.message,
            alignment: self.alignment,
            progress: self.progress,
            cancel: Cancelling::new(label.into(), message),
        }
    }

    // Out of line, so the popup's laid-out text is in this frame, gone
    // before the work, not in the caller's while the work runs.
    /// Draws it now, over what the panel shows, and hands it to the panel
    /// before the work that follows blocks.
    ///
    /// Call it in `update`, just before the work. The screen paints again
    /// once `update` returns, which clears it, so nothing is left behind
    /// whether or not [`hide`](ShownPopup::hide) is called; dropping what it
    /// returns asks for that repaint too. Without a bar, what it returns
    /// keeps only where the popup sits: its message is let go before the work.
    ///
    /// A popup shown before it, with no paint since, is papered over first,
    /// so a narrower one leaves nothing of it on the panel.
    #[inline(never)]
    pub fn show(self) -> ShownPopup<'a, Progress> {
        let mut drawn = self.laid_out();
        put_up(&mut drawn);
        ShownPopup::new(Progress::keep(drawn))
    }
}

/// Draws `drawn` now, over the popup shown before it, and hands it to the
/// panel: what [`Popup::show`] and [`ShownPopup::message`] both do.
fn put_up<Progress: Bar>(drawn: &mut Drawn<'_, Progress>) {
    Node::<()>::measure(drawn, Renderer::screen_size());
    shown::clear_last();
    Node::<()>::render(&*drawn, Point::ORIGIN);
    shown::keep(place(&drawn.text, drawn.alignment, Size::ZERO));
    Renderer::refresh();
}

/// A [`Popup`] as it is drawn: in the cover layer, or kept by a
/// [`ShownPopup`] with a bar, to draw again. Public in name only, as
/// [`sealed::Bar`] is: nothing outside the crate can reach it.
pub struct Drawn<'a, Progress, Cancel = ()> {
    text: Text<'a>,
    alignment: Alignment2D,
    progress: Progress,
    cancel: Cancel,
}

pub(crate) mod sealed {
    use super::Drawn;
    use crate::geometry::{Point, Rect, Size};
    use crate::layout::Alignment2D;
    use crate::view::Interactions;
    use crate::widgets::Text;

    /// What a [`Popup`](super::Popup) shows under its message: nothing, `()`, or a bar
    /// filled to a percentage, `u32`. A type, so a popup without a bar
    /// links none of its drawing.
    pub trait Bar: Sized {
        /// What a shown popup keeps: where it sits without a bar; the
        /// popup, to draw again, with one.
        #[doc(hidden)]
        type Kept<'a>;
        /// Keeps of `popup` what [`Kept`](Bar::Kept) says.
        #[doc(hidden)]
        fn keep(popup: Drawn<'_, Self>) -> Self::Kept<'_>;
        /// Puts the popup `kept` up again saying `text`, where it was.
        #[doc(hidden)]
        fn retitle<'a>(kept: &mut Self::Kept<'a>, text: Text<'a>);
        /// Reports the popup at `panel` saying `label`, and fills the bar's
        /// share of `bar`.
        #[doc(hidden)]
        fn draw(&self, panel: Rect, label: &str, bar: Rect);
    }

    /// What a [`Popup`](super::Popup) offers under its message: nothing,
    /// `()`, or a button that stops the work. A type, so a popup without
    /// one links none of it and takes no input.
    pub trait Cancel<M> {
        /// Measures its button, if it has one.
        #[doc(hidden)]
        fn measure(&mut self);
        /// The room it takes under the message, its margin included.
        #[doc(hidden)]
        fn size(&self) -> Size;
        /// Draws its button, its top centre at `at`.
        #[doc(hidden)]
        fn draw(&self, at: Point);
        /// Takes the screen's input for its button, under `text`.
        #[doc(hidden)]
        fn declare(&mut self, text: &Text<'_>, alignment: Alignment2D, out: &mut Interactions<M>);
    }
}

impl<M> sealed::Cancel<M> for () {
    fn measure(&mut self) {}

    fn size(&self) -> Size {
        Size::ZERO
    }

    fn draw(&self, _at: Point) {}

    fn declare(&mut self, _text: &Text<'_>, _alignment: Alignment2D, _out: &mut Interactions<M>) {}
}

/// Where the panel goes, its rim included, once `text` is measured: its
/// line, what goes `under` it and margins, placed in the content as `alignment` says. Worked out
/// when it is drawn rather than kept, so a popup is no larger than its
/// message and where it goes.
fn place(text: &Text<'_>, alignment: Alignment2D, under: Size) -> Rect {
    let area = crate::screen::content_area(true);
    let line = Node::<()>::size(text);
    let width = line.width.max(under.width) + EDGES;
    let size = Size::new(width, line.height + 2 * (MARGIN_Y + RIM) + under.height);
    let at = alignment.place(area.size, size);
    let mut top = area.y() + at.y;
    if alignment.vertical == Alignment::Start {
        let near = Renderer::screen_size().height * TOP_PER_MILLE / 1000;
        top = near.min(area.bottom() - size.height).max(top);
    }
    Rect::new(area.x() + at.x, top, size.width, size.height)
}

/// Draws `panel`'s rim in paper, the panel in ink inside it and `text` on
/// it at `at`. Answers where a bar goes: `BAR` tall, centred in the margin
/// under the message less a pixel, as wide as it. Shared by every popup.
fn draw(text: &Text<'_>, panel: Rect, at: Point) -> Rect {
    Renderer::fill_shape(panel, Shape::Rounded(RADIUS + RIM), Ink::White);
    let inside = Rect::new(
        panel.x() + RIM,
        panel.y() + RIM,
        panel.width() - 2 * RIM,
        panel.height() - 2 * RIM,
    );
    Renderer::fill_shape(inside, Shape::Rounded(RADIUS), Ink::Black);
    Node::<()>::render(text, at);
    let line = Node::<()>::size(text);
    let top = at.y + line.height + MARGIN_Y / 2 - BAR / 2 - 1;
    Rect::new(at.x, top, line.width, BAR)
}

/// The panel, and where its message goes: centred across it, a margin
/// under its top.
fn inside(text: &Text<'_>, alignment: Alignment2D, under: Size) -> (Rect, Point) {
    let panel = place(text, alignment, under);
    let left = panel.x() + (panel.width() - Node::<()>::size(text).width) / 2;
    (panel, Point::new(left, panel.y() + RIM + MARGIN_Y))
}

/// Where what goes under the message has its top centre, in `panel`, the
/// message at `at`.
fn below(text: &Text<'_>, panel: Rect, at: Point) -> Point {
    let top = at.y + Node::<()>::size(text).height + MARGIN_Y;
    Point::new(panel.x() + panel.width() / 2, top)
}

#[cfg(not(feature = "engine"))]
impl<M, Progress, Cancel> crate::view::engine::ANode<M> for Drawn<'_, Progress, Cancel> {}
impl<M, Progress: Bar, Cancel: sealed::Cancel<M>> Node<M> for Drawn<'_, Progress, Cancel> {
    /// Measures the message, on one line as wide as the content less the
    /// margins, and the button under it.
    fn measure(&mut self, _available: Size) {
        let area = crate::screen::content_area(true);
        let offer = Size::new(area.width() - EDGES, area.height());
        Node::<()>::measure(&mut self.text, offer);
        self.cancel.measure();
    }

    /// Nothing in the layout: it sits over the screen, not in it.
    fn size(&self) -> Size {
        Size::ZERO
    }

    /// The panel and its message, then the bar and the button under the
    /// message.
    fn render(&self, _origin: Point) {
        let (panel, at) = inside(&self.text, self.alignment, self.cancel.size());
        let bar = draw(&self.text, panel, at);
        self.progress.draw(panel, self.text.as_str(), bar);
        self.cancel.draw(below(&self.text, panel, at));
    }

    /// Nothing, or the button's, which takes the screen's input.
    fn interactions(&mut self, _origin: Point, out: &mut Interactions<M>) {
        self.cancel.declare(&self.text, self.alignment, out);
    }
}

#[cfg(test)]
mod tests;
