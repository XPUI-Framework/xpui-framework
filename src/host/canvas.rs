//! Drawing primitives.

use crate::geometry::{Point, Rect, Size};
use crate::host::metrics::{FontId, FontStyle};
use crate::host::shapes::{self, Ink, Shape};

/// An icon the host owns.
///
/// Deliberately opaque numbers: which glyph these select is the host's
/// business. Naming them here would tie the framework to one product's assets.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IconRef {
    /// Which icon, in whatever numbering the host uses.
    pub kind: u16,
    /// A variant of the same icon, where the host offers one (solid vs outline).
    pub variant: u8,
    /// Preferred edge length; the host picks the nearest size it ships.
    pub size: i32,
}

impl IconRef {
    /// Icon `kind` in its first variant, asking for a 32-pixel edge.
    pub fn new(kind: u16) -> Self {
        IconRef {
            kind,
            variant: 0,
            size: 32,
        }
    }
}

/// The framebuffer, as the framework sees it.
pub trait Surface {
    /// The panel's size in logical pixels, in the current orientation.
    fn screen_size(&self) -> Size;

    /// Clears to background.
    ///
    /// A screen painting over what is already there — an overlay — must not
    /// call this.
    fn clear(&self);

    /// Draws `text` with its **top-left** corner at `origin`.
    ///
    /// Not a baseline. Most drawing libraries take one, so this is the single
    /// obligation a new backend is most likely to get backwards, and getting it backwards
    /// puts every glyph one line too high while everything still compiles and
    /// every stack-depth test still passes. Convert on the way in: add the
    /// face's ascent, so the whole line occupies `[y, y + line_height)` and
    /// the rectangle the framework reserved is the rectangle you fill.
    ///
    /// [`TextMetrics::text_width`](crate::host::TextMetrics::text_width) must agree with what this paints, or a
    /// label reserved to fit will overrun the space it was given.
    fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle);

    /// Fills `rect`; `black` false means background.
    fn fill_rect(&self, rect: Rect, black: bool);

    /// Outlines `rect` in ink, one pixel wide, inside its bounds.
    fn stroke_rect(&self, rect: Rect);

    /// A one-pixel line in ink from `from` to `to`, both ends included.
    fn draw_line(&self, from: Point, to: Point);

    /// Fills `rect` with a 50% dither, which reads as grey on a 1-bit panel.
    ///
    /// `light` picks which checkerboard parity takes ink, so two adjacent
    /// dithers can differ.
    fn fill_rect_dither(&self, rect: Rect, light: bool);

    /// Darkens `rect` while leaving what is already drawn there legible.
    ///
    /// Unlike [`fill_rect_dither`](Surface::fill_rect_dither), which clears
    /// before it patterns, this only adds ink — on one checkerboard parity, so
    /// about half of what was behind survives. Use it to push a background
    /// back behind an overlay without repainting it.
    fn scrim(&self, rect: Rect);

    /// Confines drawing to `rect`, or lifts the clip when it is `None`.
    ///
    /// A view taller than the space it was given - a scrolling one - relies on
    /// this to keep its overflow off the chrome around it.
    ///
    /// One clip, not a stack: `Some` replaces whatever was set. Nesting is
    /// [`Renderer`]'s job, which always passes the whole clip in force, already
    /// intersected with every clip outside it.
    fn set_clip(&self, rect: Option<Rect>);

    /// Draws a 1-bpp bitmap of `size` with its top-left corner at `origin`.
    ///
    /// Row-major, MSB first, `(size.width + 7) / 8` bytes per row, and
    /// **bit 0 is ink** — inverted from the usual convention.
    fn draw_image(&self, origin: Point, data: &[u8], size: Size);

    /// Draws `icon` with its top-left corner at `origin`, at the size
    /// [`icon_size`](Surface::icon_size) answers.
    fn draw_icon(&self, origin: Point, icon: IconRef);

    /// Edge length the host would actually draw, or 0 if it ships nothing for
    /// this icon.
    fn icon_size(&self, icon: IconRef) -> i32;

    /// Fills `shape` inside `rect` with `ink`.
    ///
    /// The default draws one-pixel rows with
    /// [`fill_rect`](Surface::fill_rect) and
    /// [`fill_rect_dither`](Surface::fill_rect_dither), so every backend has it;
    /// one with rounded rectangles of its own should override it.
    fn fill_shape(&self, rect: Rect, shape: Shape, ink: Ink) {
        shapes::fill(self, rect, shape, ink)
    }

    /// Outlines `shape` inside `rect`, `width` pixels wide, in `ink`.
    ///
    /// The stroke lies inside `rect`, as [`stroke_rect`](Surface::stroke_rect)
    /// does. A width of half the shorter side or more fills the shape.
    fn stroke_shape(&self, rect: Rect, shape: Shape, width: i32, ink: Ink) {
        shapes::stroke(self, rect, shape, width, ink)
    }

    /// A line in `ink`, `width` pixels wide, centred on the line from `from`
    /// to `to`.
    ///
    /// A `width` of 0 or less is drawn one pixel wide: a
    /// [`Path`](crate::Path) with no width of its own, under no
    /// [`line_width`](crate::Modifiers::line_width), asks for 0. The default
    /// draws a square pen along the line, so it reaches half of `width` past
    /// each end, and a slanted line is up to 1.4 times as thick as a
    /// straight one.
    fn draw_thick_line(&self, from: Point, to: Point, width: i32, ink: Ink) {
        shapes::thick_line(self, from, to, width, ink)
    }

    /// Fills the triangle with corners `first`, `second` and `third`, edges included.
    fn fill_triangle(&self, first: Point, second: Point, third: Point, ink: Ink) {
        shapes::triangle(self, first, second, third, ink)
    }

    /// [`draw_text`](Surface::draw_text) in `ink`: [`Ink::White`] is light text
    /// on a dark fill.
    ///
    /// The default can only draw ink, so a backend that leaves it alone shows
    /// white text as black. Override it.
    fn draw_text_ink(&self, origin: Point, text: &str, font: FontId, style: FontStyle, ink: Ink) {
        let _ = ink;
        self.draw_text(origin, text, font, style)
    }

    /// Hands what has been drawn to the panel now, in the middle of a frame:
    /// a [`Popup`](crate::Popup) shown before work that blocks.
    ///
    /// A host that refreshes the panel only after a frame (e-ink) does it
    /// here too. The default does nothing, for a host whose panel shows each
    /// draw as it lands.
    fn refresh(&self) {}

    /// Reports what a component is, for tests: its `kind`, the `rect` it drew
    /// in as far as the clip in force shows it, its `label` and its state as
    /// `key=value` pairs. A component the clip hides entirely is not reported.
    ///
    /// Only with the `inspect` feature, and nothing is drawn. Components call
    /// it through [`describe!`](crate::describe). The default ignores it; a
    /// backend whose host records reports for tests forwards it.
    #[cfg(feature = "inspect")]
    fn describe(&self, kind: &str, rect: Rect, label: &str, props: &[(&str, &str)]) {
        let _ = (kind, rect, label, props);
    }
}

/// The framebuffer, as XPUI's primitives reach for it.
///
/// A thin façade over the installed [`Surface`] so a primitive writes
/// `Renderer::fill_rect(..)` rather than plumbing a host reference through
/// every call. Its drawing is XPUI's own unless the `engine` feature is on:
/// an application draws with a [`Canvas`](crate::Canvas)'s pen. What it
/// answers, such as [`screen_size`](Renderer::screen_size), is anyone's.
pub struct Renderer;

impl Renderer {
    /// See [`Surface::describe`].
    ///
    /// Components call it through [`describe!`](crate::describe).
    #[cfg(feature = "inspect")]
    pub fn describe(kind: &str, rect: Rect, label: &str, props: &[(&str, &str)]) {
        if super::inspect::silenced() {
            return;
        }
        if let Some(shown) = super::clip::shown(rect) {
            super::current().describe(kind, shown, label, props)
        }
    }

    /// See [`Surface::screen_size`].
    pub fn screen_size() -> Size {
        super::current().screen_size()
    }

    /// Hands what has been drawn to the panel now, in the middle of a frame.
    ///
    /// See [`Surface::refresh`] for the host contract. Most screens never call
    /// it: the host refreshes after the screen settles. A screen that paints a
    /// frame before blocking work calls it after that frame is painted, before
    /// the next step runs.
    pub fn refresh() {
        super::current().refresh()
    }

    /// The whole panel, as a rect at the origin.
    pub fn screen_bounds() -> Rect {
        Rect {
            origin: Point::ORIGIN,
            size: Self::screen_size(),
        }
    }

    drawing! {
        /// See [`Surface::clear`].
        fn clear() {
            super::current().clear()
        }
    }

    drawing! {
        /// See [`Surface::draw_text`].
        fn draw_text(origin: Point, text: &str, font: FontId, style: FontStyle) {
            super::current().draw_text(origin, text, font, style)
        }
    }

    drawing! {
        /// See [`Surface::fill_rect`].
        fn fill_rect(rect: Rect, black: bool) {
            super::current().fill_rect(rect, black)
        }
    }

    drawing! {
        /// See [`Surface::stroke_rect`].
        #[cfg_attr(
            not(feature = "engine"),
            expect(dead_code, reason = "a primitive outside XPUI draws with it; none inside does")
        )]
        fn stroke_rect(rect: Rect) {
            super::current().stroke_rect(rect)
        }
    }

    drawing! {
        /// See [`Surface::draw_line`].
        fn draw_line(from: Point, to: Point) {
            super::current().draw_line(from, to)
        }
    }

    drawing! {
        /// See [`Surface::fill_rect_dither`].
        fn fill_rect_dither(rect: Rect, light: bool) {
            super::current().fill_rect_dither(rect, light)
        }
    }

    drawing! {
        /// See [`Surface::scrim`].
        fn scrim(rect: Rect) {
            super::current().scrim(rect)
        }
    }

    drawing! {
        /// See [`Surface::draw_image`].
        fn draw_image(origin: Point, data: &[u8], size: Size) {
            super::current().draw_image(origin, data, size)
        }
    }

    drawing! {
        /// See [`Surface::draw_icon`].
        fn draw_icon(origin: Point, icon: IconRef) {
            super::current().draw_icon(origin, icon)
        }
    }

    /// See [`Surface::icon_size`].
    pub fn icon_size(icon: IconRef) -> i32 {
        super::current().icon_size(icon)
    }

    drawing! {
        /// See [`Surface::fill_shape`].
        fn fill_shape(rect: Rect, shape: Shape, ink: Ink) {
            super::current().fill_shape(rect, shape, ink)
        }
    }

    drawing! {
        /// See [`Surface::stroke_shape`].
        fn stroke_shape(rect: Rect, shape: Shape, width: i32, ink: Ink) {
            super::current().stroke_shape(rect, shape, width, ink)
        }
    }

    drawing! {
        /// See [`Surface::draw_thick_line`].
        fn draw_thick_line(from: Point, to: Point, width: i32, ink: Ink) {
            super::current().draw_thick_line(from, to, width, ink)
        }
    }

    drawing! {
        /// See [`Surface::fill_triangle`].
        fn fill_triangle(first: Point, second: Point, third: Point, ink: Ink) {
            super::current().fill_triangle(first, second, third, ink)
        }
    }

    drawing! {
        /// See [`Surface::draw_text_ink`].
        fn draw_text_ink(origin: Point, text: &str, font: FontId, style: FontStyle, ink: Ink) {
            super::current().draw_text_ink(origin, text, font, style, ink)
        }
    }
}
