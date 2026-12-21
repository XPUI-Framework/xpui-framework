//! How a bar is drawn: by the theme, or by XPUI from a track, a fill, a
//! shape and an outline.

use crate::geometry::Rect;
use crate::host::{Ink, Renderer, Shape, Theme};

/// What draws a style that is not the theme's. A function rather than a
/// flag: only the presets and changers that draw name it, so an app that
/// keeps the theme's bar links none of the drawing.
type Draw = fn(&ProgressBarStyle, Rect, u32, u32);

/// How the bar of a [`Linear`](crate::Linear) progress view is drawn: the
/// theme's, or a track with the part done filled over it.
///
/// Start from [`themed`](ProgressBarStyle::themed), the default, or
/// [`filled`](ProgressBarStyle::filled) and change what differs; a change to
/// `themed` is that change to `filled`. A [`Shape::Rect`] fill is as wide as
/// the share done, 1 pixel at least above zero; a [`Shape::Capsule`] fill is
/// never narrower than the bar is tall above zero, so a small value is a
/// round dot rather than a sliver. A zero value fills nothing, and a zero
/// total draws nothing.
///
/// ```rust
/// # use xpui::{Ink, ProgressBarStyle, ProgressView, Shape};
/// # xpui::testing::install();
/// // A light grey capsule, the part read black, with no outline.
/// const READ: ProgressBarStyle = ProgressBarStyle::filled()
///     .track(Ink::LightGrey)
///     .shape(Shape::Capsule);
/// ProgressView::percent(37).bar_style(READ);
/// ```
#[derive(Copy, Clone, Debug)]
pub struct ProgressBarStyle {
    /// `None` is the theme's bar, which draws none of the parts below.
    draw: Option<Draw>,
    /// Across the whole bar, under the part done.
    track: Ink,
    /// The part done.
    fill: Ink,
    /// The track's, the part done's and the outline's.
    shape: Shape,
    /// The outline's width, 0 for none, and ink, over the rest.
    stroke: (i32, Ink),
}

impl ProgressBarStyle {
    /// The theme's bar, the default: drawn by the host as its own bars are.
    pub const fn themed() -> Self {
        ProgressBarStyle {
            draw: None,
            track: Ink::LightGrey,
            fill: Ink::Black,
            shape: Shape::Rect,
            stroke: (0, Ink::Black),
        }
    }

    /// Drawn by XPUI: an [`Ink::LightGrey`] track, the part done
    /// [`Ink::Black`] over it, square, with no outline.
    pub const fn filled() -> Self {
        ProgressBarStyle::themed().drawn()
    }

    /// `ink` across the whole bar, under the part done.
    pub const fn track(mut self, ink: Ink) -> Self {
        self.track = ink;
        self.drawn()
    }

    /// The part done in `ink`.
    pub const fn fill(mut self, ink: Ink) -> Self {
        self.fill = ink;
        self.drawn()
    }

    /// The track, the part done and the outline in `shape`: [`Shape::Rect`],
    /// the default, or [`Shape::Capsule`].
    pub const fn shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self.drawn()
    }

    /// An outline `width` pixels wide in `ink`, inside the bar's edge, over
    /// the track and the part done; 0 wide, none.
    pub const fn stroke(mut self, width: i32, ink: Ink) -> Self {
        self.stroke = (if width > 0 { width } else { 0 }, ink);
        self.drawn()
    }

    /// No outline.
    pub const fn no_stroke(mut self) -> Self {
        self.stroke.0 = 0;
        self.drawn()
    }

    /// This style, drawn by XPUI from its parts.
    const fn drawn(mut self) -> Self {
        self.draw = Some(paint);
        self
    }

    /// Draws a bar at `current` out of a non-zero `total` in `bounds`.
    pub(crate) fn draw(&self, bounds: Rect, current: u32, total: u32) {
        match self.draw {
            None => Theme::draw_progress_bar(bounds, current, total),
            Some(draw) => draw(self, bounds, current, total),
        }
    }

    /// How wide the part done is, at `current` out of `total`, in a bar
    /// `width` by `height`: the share, at least 1 pixel above zero, and at
    /// least `height` in a capsule, or twice its radius in a rounded rect.
    pub(crate) fn done(&self, width: i32, height: i32, current: u32, total: u32) -> i32 {
        if current == 0 || total == 0 || width <= 0 {
            return 0;
        }
        // 32-bit: a `u64` divide costs a kilobyte on a 32-bit target. Both
        // halved until `width * part` fits, not shifted by a count of leading
        // zeros, which a target without the instruction spends 300 bytes on.
        let (across, mut whole, mut part) = (width as u32, total, current.min(total));
        while across.checked_mul(part).is_none() {
            (whole, part) = (whole >> 1, part >> 1);
        }
        let share = (across * part / whole.max(1)) as i32;
        let least = match self.shape {
            Shape::Rect => 1,
            Shape::Rounded(radius) => (2 * radius).min(height),
            Shape::Capsule | Shape::Circle => height,
        };
        // Not `clamp`, whose check links a panic.
        share.max(least).max(1).min(width)
    }
}

/// Draws `style`'s bar at `current` out of `total` in `bounds`: the track,
/// the part done over it, then the outline.
fn paint(style: &ProgressBarStyle, bounds: Rect, current: u32, total: u32) {
    Renderer::fill_shape(bounds, style.shape, style.track);
    let done = style.done(bounds.width(), bounds.height(), current, total);
    if done > 0 {
        let part = Rect::new(bounds.x(), bounds.y(), done, bounds.height());
        Renderer::fill_shape(part, style.shape, style.fill);
    }
    let (width, ink) = style.stroke;
    if width > 0 {
        Renderer::stroke_shape(bounds, style.shape, width, ink);
    }
}

impl PartialEq for ProgressBarStyle {
    fn eq(&self, other: &Self) -> bool {
        // One function draws every style the theme does not.
        self.draw.is_some() == other.draw.is_some()
            && self.track == other.track
            && self.fill == other.fill
            && self.shape == other.shape
            && self.stroke == other.stroke
    }
}

impl Eq for ProgressBarStyle {}

impl Default for ProgressBarStyle {
    fn default() -> Self {
        ProgressBarStyle::themed()
    }
}
