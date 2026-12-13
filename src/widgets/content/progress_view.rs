//! Progress: a bar and its figure, or a ring of dots while the share done
//! is not known.

use alloc::borrow::Cow;
use core::marker::PhantomData;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Ink, Renderer, Shape, Theme, ThemeMetric};
use crate::layout::{Alignment, Alignment2D, Description, Modifiers};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};
use crate::widgets::{ProgressBar, Text};

mod figures;

pub(super) use figures::percent_figure;

/// Between the bar and its label.
const GAP: i32 = 8;

/// Progress: a bar with its figure, or a ring while the share is unknown.
///
/// As SwiftUI's: [`new`](ProgressView::new) has no value and is
/// [`Circular`], a ring of dots as tall as a line of body text, its label
/// after it; [`value`](ProgressView::value) is [`Linear`], a bar taking the
/// width it is offered, "62%" after it unless labelled. The figure's room is
/// as wide as "100%", so a column of bars lines up.
/// [`progress_view_style`](ProgressView::progress_view_style) picks the
/// other. The ring moves only by [`step`](ProgressView::step): it says
/// "busy", until the screen is drawn without it.
///
/// ```rust
/// # use xpui::{Linear, ProgressView};
/// # xpui::testing::install();
/// ProgressView::percent(62);
/// ProgressView::value(3, 12).label("3 of 12");
/// ProgressView::new().label("Opening…");
/// ProgressView::new().progress_view_style(Linear);
/// ```
pub struct ProgressView<'a, Style = Linear> {
    current: u32,
    total: u32,
    label: Option<Cow<'a, str>>,
    /// A bar's height; negative is the theme's.
    height: i32,
    style: PhantomData<Style>,
}

/// A bar as tall as the theme draws it.
const THEMED: i32 = -1;

/// The bar style of a [`ProgressView`], SwiftUI's `.linear`.
///
/// A style is a type, so an app showing only rings links no bar, and one
/// showing only bars no ring.
#[derive(Clone, Copy, Debug, Default)]
pub struct Linear;

/// The ring style of a [`ProgressView`], SwiftUI's `.circular`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Circular;

impl Default for ProgressView<'_, Circular> {
    fn default() -> Self {
        ProgressView::new()
    }
}

impl ProgressView<'_, Circular> {
    /// Work under way of no known length: a ring, unlabelled.
    pub fn new() -> Self {
        ProgressView {
            current: 0,
            total: 0,
            label: None,
            height: THEMED,
            style: PhantomData,
        }
    }
}

impl ProgressView<'_, Circular> {
    /// The ring with its inked dots moved `step` places on, clockwise.
    ///
    /// Pass a count the screen keeps and bumps in `update` on each progress
    /// report it already gets, a download's say: the ring moves when the work
    /// does, never on a timer, and the same count draws the same ring. Eight
    /// steps go round once.
    ///
    /// ```rust
    /// # use xpui::ProgressView;
    /// # xpui::testing::install();
    /// # let reports = 3;
    /// ProgressView::new().step(reports);
    /// ```
    pub fn step(mut self, step: u32) -> Self {
        self.current = step;
        self
    }
}

impl ProgressView<'_, Linear> {
    /// `current` out of `total`, labelled with the percentage.
    pub fn value(current: u32, total: u32) -> Self {
        ProgressView {
            current,
            total,
            label: None,
            height: THEMED,
            style: PhantomData,
        }
    }

    /// `percent` out of 100.
    pub fn percent(percent: u32) -> Self {
        Self::value(percent.min(100), 100)
    }

    /// The bar `height` pixels tall, rather than as the theme draws it.
    ///
    /// ```rust
    /// # use xpui::ProgressView;
    /// # xpui::testing::install();
    /// ProgressView::percent(72).label("").height(16);
    /// ```
    pub fn height(mut self, height: i32) -> Self {
        self.height = height;
        self
    }

    pub(super) fn percentage(&self) -> i32 {
        if self.total == 0 {
            return 0;
        }
        // 32-bit: a `u64` divide costs a kilobyte on a 32-bit target. Scaled
        // down first, so `current * 100` cannot overflow.
        let shift = (32 - self.total.leading_zeros()).saturating_sub(24);
        let total = (self.total >> shift).max(1);
        let current = (self.current.min(self.total) >> shift).min(total);
        (current * 100 / total) as i32
    }
}

impl<'a, Style> ProgressView<'a, Style> {
    /// Labels it `label` rather than with the percentage.
    ///
    /// An empty label leaves the bar alone: across the whole width, and only
    /// as tall as the bar, with no line kept for a figure.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws it in `style`: [`Linear`] or [`Circular`].
    ///
    /// A ring shows no value; a bar with none is empty.
    pub fn progress_view_style<Other>(self, style: Other) -> ProgressView<'a, Other> {
        let _ = style;
        ProgressView {
            current: self.current,
            total: self.total,
            label: self.label,
            height: self.height,
            style: PhantomData,
        }
    }
}

/// What a bar reports: its label, value and total.
fn report(label: &str, current: u32, total: u32) -> Description {
    #[cfg(feature = "inspect")]
    {
        let number = |value: u32| crate::host::inspect::Num::new(value as i32);
        let (value, total) = (number(current), number(total));
        Description::new("progress", label)
            .state("value", value.as_str())
            .state("total", total.as_str())
            .whole()
    }
    #[cfg(not(feature = "inspect"))]
    {
        let _ = (current, total);
        Description::new("progress", label)
    }
}

impl<M: 'static> View<M> for ProgressView<'_, Linear> {
    fn body(self) -> impl View<M> {
        let report = report(
            self.label.as_deref().unwrap_or(""),
            self.current,
            self.total,
        );
        let font = Font::ui_small();
        // The room is the widest the figure can be, laid out and not drawn,
        // so it shrinks as a cut text does when half the width is less. A
        // percentage and its room are borrowed: a bar copies no words.
        let (figure, widest) = match self.label {
            Some(label) if label.is_empty() => (None, Cow::Borrowed("")),
            Some(label) => (Some(label.clone()), label),
            None => (
                Some(Cow::Borrowed(percent_figure(self.percentage()))),
                Cow::Borrowed("100%"),
            ),
        };

        let figure = figure.map(|figure| {
            crate::layout::hidden(Text::new(widest).font(font))
                .overlay(Text::new(figure).font(font))
                .align(Alignment2D::TRAILING)
        });
        let figure = figure.map(crate::layout::half_width);
        Gauge {
            bar: View::lower(
                ProgressBar::new(self.current, self.total, self.height),
                Seal,
            ),
            figure: figure.map(|figure| View::lower(figure, Seal)),
            measured: Size::ZERO,
        }
        // Too narrow for the gap and the room: the gap goes, not the
        // offer, and the figure keeps the trailing edge.
        .compressible(Alignment::End)
        .describe(report)
    }
}

/// Where each of the ring's eight dots sits, in thousandths of its radius,
/// clockwise from the top.
const DOTS: [(i32, i32); 8] = [
    (0, -1000),
    (707, -707),
    (1000, 0),
    (707, 707),
    (0, 1000),
    (-707, 707),
    (-1000, 0),
    (-707, -707),
];

/// How many of the ring's dots, the last before the top one, are filled;
/// the rest are outlined. Grey would be a dither on e-paper, too faint at
/// this size.
const INKED: usize = 3;

impl<M: 'static> View<M> for ProgressView<'_, Circular> {
    /// The ring, and the label after it when there is one.
    fn body(self) -> impl View<M> {
        let label = self.label.as_deref().unwrap_or("");
        let report = Description::new("progress", label).state("value", "none");
        let label = self
            .label
            .filter(|label| !label.is_empty())
            .map(|label| View::lower(Text::new(label).font(Font::ui_small()), Seal));
        // Held in place, as a bar is: a ring puts nothing on the heap.
        Gauge {
            bar: Ring {
                step: self.current,
                measured: Size::ZERO,
            },
            figure: label,
            measured: Size::ZERO,
        }
        .describe(report)
    }
}

/// The ring of a [`Circular`] progress view, as tall and as wide as a line
/// of body text.
#[derive(Default)]
pub(crate) struct Ring {
    /// How many dots the inked ones have moved on, clockwise.
    pub(crate) step: u32,
    measured: Size,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Ring {}
impl<M> Node<M> for Ring {
    fn measure(&mut self, _available: Size) {
        let side = Ring::side();
        self.measured = Size::new(side, side);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        Ring::draw(
            Rect {
                origin,
                size: self.measured,
            },
            self.step,
        );
    }
}

impl Ring {
    /// A ring's side: a line of body text.
    pub(crate) fn side() -> i32 {
        Theme::metric(ThemeMetric::HeaderHeight) - 16
    }

    /// Draws a ring in the square `bounds`, its inked dots `step` on.
    pub(crate) fn draw(bounds: Rect, step: u32) {
        let side = bounds.width();
        let dot = (side / 4).max(3);
        let reach = (side - dot) / 2;
        for (index, (across, down)) in DOTS.iter().enumerate() {
            let x = bounds.x() + reach + across * reach / 1000;
            let y = bounds.y() + reach + down * reach / 1000;
            let rect = Rect::new(x, y, dot, dot);
            let turned = (index + DOTS.len() - step as usize % DOTS.len()) % DOTS.len();
            match turned >= DOTS.len() - INKED {
                true => Renderer::fill_shape(rect, Shape::Circle, Ink::Black),
                false => Renderer::stroke_shape(rect, Shape::Circle, 1, Ink::Black),
            }
        }
    }
}

impl<M> View<M> for Ring {
    crate::view::primitive!(M);
}

/// The bar and the figure after it, `GAP` apart and centred across, the bar
/// given what the figure leaves: a two-child `HStack` held in place, so a
/// bar puts nothing on the heap.
struct Gauge<Bar, Figure> {
    bar: Bar,
    figure: Option<Figure>,
    measured: Size,
}

impl<Bar, Figure> Gauge<Bar, Figure> {
    /// Where the bar and the figure go, at `origin`.
    fn places<M>(&self, origin: Point) -> (Point, Point)
    where
        Bar: Node<M>,
        Figure: Node<M>,
    {
        let bar = self.bar.size();
        let across = |height: i32| ((self.measured.height - height) / 2).max(0);
        let figure = self
            .figure
            .as_ref()
            .map_or(0, |figure| figure.size().height);
        (
            origin.offset(0, across(bar.height)),
            origin.offset(bar.width + GAP, across(figure)),
        )
    }
}

#[cfg(not(feature = "engine"))]
impl<M, Bar: Node<M>, Figure: Node<M>> crate::view::engine::ANode<M> for Gauge<Bar, Figure> {}
impl<M, Bar: Node<M>, Figure: Node<M>> Node<M> for Gauge<Bar, Figure> {
    fn measure(&mut self, available: Size) {
        let (mut room, mut tall) = (0, 0);
        if let Some(figure) = &mut self.figure {
            figure.measure(available);
            let size = figure.size();
            (room, tall) = (size.width + GAP, size.height);
        }
        let offer = Size::new((available.width - room).max(0), available.height);
        self.bar.measure(offer);
        let bar = self.bar.size();
        self.measured = Size::new(bar.width + room, bar.height.max(tall));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let (bar, figure) = self.places(origin);
        self.bar.render(bar);
        self.figure.render(figure);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let (bar, figure) = self.places(origin);
        self.bar.interactions(bar, out);
        self.figure.interactions(figure, out);
    }
}

impl<M, Bar: Node<M>, Figure: Node<M>> View<M> for Gauge<Bar, Figure> {
    crate::view::primitive!(M);
}
