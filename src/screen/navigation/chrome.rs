//! The two leaves a [`NavigationScreen`](super::NavigationScreen) is laid
//! out round: the bar, in the room a toolbar leaves it, and the button
//! hints, drawn by the host.

use alloc::string::String;

use super::bar::{Bar, FitPage, ShowPage, shown_title};
use crate::geometry::{Point, Size};
use crate::host::{Hint, ScreenChrome, ValueMode};
use crate::view::{Element, InputMask, Interactions, Node, Trigger};
use crate::widgets::Paging;

/// The bar: the way back, the title, and the detail or the page, cut to
/// the room it is offered. Measured after the content, so a paged view has
/// counted its pages.
pub(super) struct BarLine {
    /// `None` asks the navigator.
    pub(super) back: Option<bool>,
    pub(super) ruled: bool,
    pub(super) titled: bool,
    pub(super) title: Option<String>,
    pub(super) detail: Option<String>,
    pub(super) paging: Option<(Paging, ShowPage, FitPage)>,
    pub(super) bar: Option<Bar>,
}

impl BarLine {
    fn shown_title(&self) -> &str {
        shown_title(&self.title, self.titled)
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for BarLine {}
impl<M> Node<M> for BarLine {
    fn measure(&mut self, available: Size) {
        let pushed = self
            .back
            .unwrap_or_else(|| crate::host::navigator().can_go_back());
        let detail = self.detail.as_deref();
        let mut bar = Bar::new(
            pushed,
            self.ruled,
            self.shown_title(),
            detail,
            available.width,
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
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(area) = self.bar.as_ref().and_then(|bar| bar.back_area(origin)) {
            out.declare(area, InputMask::TAP, Trigger::Back);
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for BarLine {}
impl<M> Element<M> for BarLine {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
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
        ScreenChrome::draw_button_hints(back, confirm, &hints[2], &hints[3]);
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Hints {}
impl<M> Element<M> for Hints {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
