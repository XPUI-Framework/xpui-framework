//! A small glyph button for the bar's toolbar.

use super::bar_height;
use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Shape};
use crate::layout::{Description, Modifiers};
use crate::screen::bar_reach;
use crate::view::{InputMask, Interactions, Node, Trigger, View};
use crate::widgets::Pen;

/// What draws a [`BarButton`]'s glyph: handed the pen and the glyph's square.
type Glyph = fn(&Pen, Rect);

/// A button for the bar's [`toolbar`](crate::NavigationScreen::toolbar): a
/// small glyph, never a title in a capsule.
///
/// `name` says what it does, for tests and for whatever reads the screen
/// aloud. It joins the focus order after the content, and is marked while
/// it holds focus. On a board with a touchscreen it takes a tap anywhere
/// from the panel's top edge to the rule, and halfway to its neighbours.
///
/// The glyph is a function that draws with a [`Pen`] in the square it is
/// handed, so an app links the glyphs it names and no others: its own, or
/// its chrome's, such as `xpui_chrome::glyph::search`. Its hairlines come
/// out as heavy as the [`line_width`](crate::Modifiers::line_width) round it, else
/// the theme's [`Stroke`](crate::host::ThemeMetric::Stroke), and never
/// under 2 pixels, so a slanted one still reads on the highlight.
///
/// ```rust
/// use xpui::prelude::*;
/// use xpui::{BarButton, NavigationScreen, Pen, Point, Rect};
///
/// /// A plus, in one-pixel strokes, as wide as a third of the square.
/// fn plus(pen: &Pen, bounds: Rect) {
///     let (x, y) = (bounds.x() + bounds.width() / 2, bounds.y() + bounds.height() / 2);
///     let reach = bounds.width() / 3;
///     pen.line(Point::new(x - reach, y), Point::new(x + reach, y), 1, Ink::Black);
///     pen.line(Point::new(x, y - reach), Point::new(x, y + reach), 1, Ink::Black);
/// }
///
/// # #[derive(Clone)]
/// # enum Msg { New, Help }
/// # xpui::testing::install();
/// # let editing = true;
/// # let _: NavigationScreen<Msg> =
/// NavigationScreen::new(Text::new("Shelf")).toolbar([
///     BarButton::new(plus, "New Shelf", Msg::New).shown(editing),
///     BarButton::help(Msg::Help),
/// ])
/// # ;
/// ```
pub struct BarButton<'a, M> {
    glyph: Glyph,
    /// Made by [`help`](Self::help): a toolbar checks, in tests, that it
    /// is last.
    #[cfg(any(test, feature = "testing"))]
    help: bool,
    name: &'a str,
    message: M,
    pub(crate) shown: bool,
}

impl<'a, M> BarButton<'a, M> {
    /// A button showing `glyph`, named `name`, that sends `message`.
    pub fn new(glyph: fn(&Pen, Rect), name: &'a str, message: M) -> Self {
        BarButton {
            glyph,
            #[cfg(any(test, feature = "testing"))]
            help: false,
            name,
            message,
            shown: true,
        }
    }

    /// The `?` button, named "Help", that sends `message`: a question mark
    /// in a ring, drawn as any other glyph is. A toolbar puts it last.
    pub fn help(message: M) -> Self {
        BarButton {
            // Named here, not chosen in `body`: an app with no `?` links no
            // question mark.
            glyph: question,
            #[cfg(any(test, feature = "testing"))]
            help: true,
            name: "Help",
            message,
            shown: true,
        }
    }

    /// Shows the button, or not: hidden, it takes no room in the bar, and
    /// the call that makes it can stay where it is.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// Is this the `?` button: a toolbar checks, in tests, that it is last.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn is_help(&self) -> bool {
        self.help
    }
}

/// The edge of the glyph in a bar `bar` tall: three fifths of it, even, so
/// the bar's height is the button's, the glyph sits clear of the ring, and
/// its middle is a whole pixel either way.
fn icon_edge(bar: i32) -> i32 {
    (bar * 3 / 5) & !1
}

/// The corners of the `?`'s hook and stem, in half units from its middle.
const HOOK: [(i8, i8); 6] = [(-2, -2), (-1, -3), (1, -3), (2, -2), (0, 0), (0, 1)];

/// A question mark in a ring: a hook of straight strokes, a stem and a
/// dot, a unit of a sixth of the edge.
fn question(pen: &Pen, bounds: Rect) {
    let middle = Point::new(
        bounds.x() + bounds.width() / 2,
        bounds.y() + bounds.height() / 2,
    );
    let radius = bounds.width() / 2 - 1;
    let diameter = radius * 2 + 1;
    let ring = Rect::new(middle.x - radius, middle.y - radius, diameter, diameter);
    pen.stroke(ring, Shape::Circle, 1, Ink::Black);
    let unit = (bounds.width() / 6).max(1);
    // The hook's corners in half units from the middle: up and round to
    // the right, back to the middle, down to the stem's foot.
    let corner = |(right, down): (i8, i8)| {
        middle.offset(i32::from(right) * unit / 2, i32::from(down) * unit / 2)
    };
    let mut from = corner(HOOK[0]);
    for &step in &HOOK[1..] {
        let to = corner(step);
        pen.line(from, to, 1, Ink::Black);
        from = to;
    }
    pen.fill(
        Rect::new(middle.x, middle.y + unit, pen.weight(), 2),
        Shape::Rect,
        Ink::Black,
    );
}

impl<M: Clone + 'static> View<M> for BarButton<'_, M> {
    /// The glyph centred in a square as tall as the bar; marked while
    /// it holds focus; a tap or Confirm sends the message.
    fn body(self) -> impl View<M> {
        let edge = bar_height();
        // Whole: the glyph is how the button looks, not a part of the
        // screen a test or a reader names.
        let report = Description::new("button", self.name)
            .state("style", "icon")
            .focus()
            .whole();
        Mark {
            draw: self.glyph,
            edge,
            message: self.message,
        }
        .focus_ring()
        .shape(Shape::Circle)
        .reported(false)
        .describe(report)
    }
}

/// The glyph, centred in a square `edge` on a side: drawn unclipped, as a
/// focus mark is, inside the square it is handed. A tap anywhere the bar
/// reaches for it, or Confirm while it holds focus, sends `message`.
struct Mark<M> {
    draw: Glyph,
    edge: i32,
    message: M,
}

#[cfg(not(feature = "engine"))]
impl<M: Clone> crate::view::engine::ANode<M> for Mark<M> {}
impl<M: Clone> Node<M> for Mark<M> {
    fn measure(&mut self, _available: Size) {}

    fn size(&self) -> Size {
        Size::exact(self.edge, self.edge)
    }

    fn render(&self, origin: Point) {
        let size = icon_edge(self.edge);
        let inset = (self.edge - size) / 2;
        (self.draw)(
            &Pen::glyph(),
            Rect::new(origin.x + inset, origin.y + inset, size, size),
        );
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let drawn = Rect::new(origin.x, origin.y, self.edge, self.edge);
        out.declare_watched(
            bar_reach(drawn),
            InputMask::DEFAULT.union(InputMask::GROWN),
            Trigger::Message(self.message.clone()),
        );
    }
}

impl<M: Clone> View<M> for Mark<M> {
    crate::view::primitive!(M);
}
