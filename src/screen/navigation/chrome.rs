//! The two leaves a [`NavigationScreen`](super::NavigationScreen) is laid
//! out round: the bar, in the room a toolbar leaves it, and the button
//! hints, drawn by the host.

use alloc::borrow::Cow;

use super::bar::{Bar, FitPage, ShowPage, shown_title};
use crate::geometry::{Point, Size};
use crate::host::{Hint, ScreenChrome, ValueMode, Walk};
use crate::view::{InputMask, Interactions, Node, Trigger, View};
use crate::widgets::Paging;

/// The bar: the way back, the title, and the detail or the page, cut to
/// the room it is offered. Measured after the content, so a paged view has
/// counted its pages.
pub(super) struct BarLine<'a> {
    /// `None` asks the navigator.
    pub(super) back: Option<bool>,
    pub(super) ruled: bool,
    pub(super) titled: bool,
    pub(super) title: Option<Cow<'a, str>>,
    pub(super) detail: Option<Cow<'a, str>>,
    pub(super) paging: Option<(Paging, ShowPage, FitPage)>,
    pub(super) bar: Option<Bar>,
}

impl BarLine<'_> {
    fn shown_title(&self) -> &str {
        shown_title(&self.title, self.titled)
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for BarLine<'_> {}
impl<M> Node<M> for BarLine<'_> {
    fn measure(&mut self, available: Size) {
        let pushed = self
            .back
            .unwrap_or_else(|| crate::host::navigator().can_go_back());
        let detail = self.detail.as_deref();
        // While the network is in use, its sign takes the end of the room.
        let sign = match crate::host::network::activity() {
            Some(_) => crate::host::network::side() + super::GAP,
            None => 0,
        };
        let mut bar = Bar::new(
            pushed,
            self.ruled,
            self.shown_title(),
            detail,
            available.width - sign,
        );
        if let Some((paging, _, fit)) = &self.paging {
            fit(paging, &mut bar);
        }
        self.bar = Some(bar);
    }

    fn size(&self) -> Size {
        self.bar.as_ref().map_or(Size::ZERO, |bar| bar.band)
    }

    fn render(&self, origin: Point) {
        let Some(bar) = &self.bar else {
            return;
        };
        // A screen that pages draws its bar through the function only
        // `paging` names, so one that never pages links none of it.
        match &self.paging {
            Some((paging, show, _)) => show(paging, bar, origin, self.shown_title()),
            None => bar.render(origin, self.shown_title(), self.detail.as_deref()),
        }
        bar.sign(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(area) = self.bar.as_ref().and_then(|bar| bar.back_area(origin)) {
            out.declare(area, InputMask::TAP, Trigger::Back);
        }
    }
}

impl<M> View<M> for BarLine<'_> {
    crate::view::primitive!(M);
}

/// The four button hints, as the screen gave them.
pub(super) struct Hints(pub(super) [Hint; 4]);

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Hints {}
impl<M> Node<M> for Hints {
    fn measure(&mut self, _: Size) {}

    fn size(&self) -> Size {
        Size::ZERO
    }

    fn render(&self, _: Point) {
        let hints = &self.0;
        // The screen said what these four keys do. While a value control has
        // the focus, two of them do something else, and the screen has no way
        // to know — so the runtime says so here rather than being asked.
        let (back, confirm) = match crate::host::value_mode() {
            ValueMode::None => (&hints[0], &hints[1]),
            ValueMode::Openable => (&hints[0], &Hint::Edit),
            ValueMode::Open => (&Hint::Cancel, &Hint::Done),
        };
        // Previous and Next say Left and Right while they walk a row, but only
        // over a slot the screen left to the host: its own word stands.
        let row = crate::host::walk() == Walk::Row;
        let previous = match &hints[2] {
            Hint::Standard if row => &Hint::Left,
            hint => hint,
        };
        let next = match &hints[3] {
            Hint::Standard if row => &Hint::Right,
            hint => hint,
        };
        ScreenChrome::draw_button_hints(back, confirm, previous, next);
    }
}

impl<M> View<M> for Hints {
    crate::view::primitive!(M);
}
