//! Content cut into pages that fit the screen, turned by swipe, key or tap.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;

use crate::geometry::{Point, Rect, Size};
use crate::view::{InputMask, Interactions, Trigger, View};
use crate::widgets::controls::bar_height;
use crate::widgets::{BackArrow, ButtonStyle, PushButton};

/// Which page is showing, shared between a screen and its [`PagedView`].
///
/// The screen keeps one in its state and hands a clone to the view each
/// frame. The view writes back how many pages its content made, so the
/// screen can turn pages from `on_swipe` or `on_key` without knowing where
/// they break: [`next`](Paging::next) stops at the last.
#[derive(Clone, Default)]
pub struct Paging(Rc<Cell<(usize, usize)>>);

impl Paging {
    /// The first page, of one.
    pub fn new() -> Self {
        Paging(Rc::new(Cell::new((0, 1))))
    }

    /// The page showing, from 0.
    pub fn page(&self) -> usize {
        self.0.get().0
    }

    /// The page and the count as one read, the count at least one.
    pub(crate) fn state(&self) -> (usize, usize) {
        let (page, count) = self.0.get();
        (page, count.max(1))
    }

    /// How many pages there were when the view last measured; 1 before.
    pub fn count(&self) -> usize {
        self.0.get().1.max(1)
    }

    /// Turns to the next page, returning whether there was one.
    pub fn next(&self) -> bool {
        let (page, count) = self.0.get();
        let turned = page + 1 < count;
        if turned {
            self.0.set((page + 1, count));
        }
        turned
    }

    /// Turns back a page, returning whether there was one.
    pub fn previous(&self) -> bool {
        let (page, count) = self.0.get();
        if page > 0 {
            self.0.set((page - 1, count));
        }
        page > 0
    }

    /// Back to the first page.
    pub fn reset(&self) {
        self.0.set((0, self.count()));
    }
}

/// A column of views cut into pages that fit, one page at a time: books on a
/// shelf, statistics, a log.
///
/// Pages break between views, wherever the next one would not fit, so a
/// screen never computes how many fit. It fills the space it is offered, and
/// the screen turns pages in its `update` with [`Paging`].
///
/// With more than one page and [`turns`](PagedView::turns) giving the
/// messages, it ends in two arrow buttons, and a vertical swipe anywhere
/// sends the same messages: on, the way the host moves a selection on; at
/// either end, nothing. Both buttons are always there, the way on first in
/// the focus order, the one that cannot turn without its capsule. The page
/// number goes in the bar: hand it the same [`Paging`] with
/// [`NavigationScreen::paging`](crate::NavigationScreen::paging).
///
/// ```rust
/// # use xpui::{PagedView, Paging, Text};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Back, On }
/// let paging = Paging::new();
/// # let _: PagedView<Msg> =
/// PagedView::new(paging.clone(), 8, (1..=40).map(|n| Text::new(xpui::join!("Row ", n))))
///     .turns(Msg::Back, Msg::On)
/// # ;
/// ```
pub struct PagedView<M> {
    paging: Paging,
    spacing: i32,
    items: Vec<Box<dyn View<M>>>,
    turns: Option<(M, M)>,
    buttons: Option<(PushButton<M>, PushButton<M>)>,
    /// The items showing: the first, and the one after the last.
    shown: (usize, usize),
    measured: Size,
}

impl<M: Clone + 'static> PagedView<M> {
    /// `items`, `spacing` apart, on the page `paging` says.
    pub fn new<V: View<M> + 'static>(
        paging: Paging,
        spacing: i32,
        items: impl IntoIterator<Item = V>,
    ) -> Self {
        let items = items
            .into_iter()
            .map(|v| Box::new(v) as Box<dyn View<M>>)
            .collect();
        PagedView {
            paging,
            spacing: spacing.max(0),
            items,
            turns: None,
            buttons: None,
            shown: (0, 0),
            measured: Size::ZERO,
        }
    }

    /// Arrow buttons sending `previous` and `next`, and the swipes down and up
    /// that send them too.
    pub fn turns(mut self, previous: M, next: M) -> Self {
        self.turns = Some((previous, next));
        self
    }

    /// How many pages the items make in `room`, and the items on `page`, or
    /// on the last page when there are fewer. One pass, nothing kept.
    fn pages(&self, room: i32, page: usize) -> (usize, (usize, usize)) {
        let (mut count, mut start, mut used) = (0, 0, 0i32);
        let mut span = None;
        for (index, item) in self.items.iter().enumerate() {
            let height = item.size().height;
            if used > 0 && used.saturating_add(self.spacing).saturating_add(height) > room {
                if count == page {
                    span = Some((start, index));
                }
                count += 1;
                start = index;
                used = 0;
            }
            let gap = if used > 0 { self.spacing } else { 0 };
            used = used.saturating_add(gap).saturating_add(height);
        }
        (count + 1, span.unwrap_or((start, self.items.len())))
    }

    /// Where the buttons' row starts, below `origin`.
    fn footer_top(&self, origin: Point) -> i32 {
        let height = self
            .buttons
            .as_ref()
            .map_or(0, |(back, _)| back.size().height);
        origin.y + self.measured.height - height
    }
}

impl<M: Clone + 'static> View<M> for PagedView<M> {
    fn measure(&mut self, available: Size) {
        let width = available.width.max(0);
        for item in &mut self.items {
            item.measure(Size::new(width, available.height));
        }
        let wanted = self.paging.page();
        let (mut count, mut shown) = self.pages(available.height, wanted);
        let turning = count > 1 && self.turns.is_some();
        if turning {
            // A button is as high as the bar whatever it holds, so the room
            // for items is known before either is built.
            let room = available.height - bar_height() - self.spacing;
            (count, shown) = self.pages(room, wanted);
        }
        let page = wanted.min(count - 1);
        self.paging.0.set((page, count));
        self.buttons = None;
        if let (true, Some((previous, next))) = (turning, &self.turns) {
            // The one that cannot turn is drawn without its capsule; both stay
            // in the focus order, so Confirm held on one keeps turning.
            let arrow = |right: bool, message: &M, idle: bool| {
                let arrow = if right {
                    BackArrow::new().mirrored()
                } else {
                    BackArrow::new()
                };
                let style = if idle {
                    ButtonStyle::Plain
                } else {
                    ButtonStyle::Bordered
                };
                let mut button = PushButton::label(arrow, message.clone()).style(style);
                button.measure(available);
                button
            };
            let back = arrow(false, previous, page == 0);
            let on = arrow(true, next, page + 1 >= count);
            self.buttons = Some((back, on));
        }
        self.shown = shown;
        self.measured = Size::new(width, available.height.max(0));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn is_flexible(&self) -> bool {
        true
    }

    fn render(&self, origin: Point) {
        crate::describe!("pages", Rect { origin, size: self.measured }, "",
            "first" => crate::host::inspect::Num::new(self.shown.0 as i32).as_str(),
            "shown" => crate::host::inspect::Num::new((self.shown.1 - self.shown.0) as i32).as_str(),
            "items" => crate::host::inspect::Num::new(self.items.len() as i32).as_str());
        let mut y = origin.y;
        for item in &self.items[self.shown.0..self.shown.1] {
            item.render(Point::new(origin.x, y));
            y += item.size().height + self.spacing;
        }
        if let Some((back, on)) = &self.buttons {
            let top = self.footer_top(origin);
            back.render(Point::new(origin.x, top));
            let width = on.size().width;
            on.render(Point::new(origin.x + self.measured.width - width, top));
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        // Swipes first, over the whole view: a swipe has no position, and the
        // first claim on the screen takes it.
        if let (Some((previous, next)), true) = (&self.turns, self.buttons.is_some()) {
            let area = Rect::new(
                origin.x,
                origin.y,
                self.measured.width,
                self.measured.height,
            );
            // On, the way the host moves a selection forward; at either end
            // the swipe is still held, by a region with no message, so it
            // turns nothing rather than walking the focus.
            let (page, count) = (self.paging.page(), self.paging.count());
            let (on, back) = match crate::host::Input::swipe_moves_selection() {
                true => (InputMask::SWIPE_DOWN, InputMask::SWIPE_UP),
                false => (InputMask::SWIPE_UP, InputMask::SWIPE_DOWN),
            };
            let turn = |turns: bool, message: &M| match turns {
                true => Trigger::Message(message.clone()),
                false => Trigger::Back,
            };
            out.declare(area, on, turn(page + 1 < count, next));
            out.declare(area, back, turn(page > 0, previous));
        }
        let mut y = origin.y;
        let (start, end) = self.shown;
        let spacing = self.spacing;
        for item in &mut self.items[start..end] {
            item.interactions(Point::new(origin.x, y), out);
            y += item.size().height + spacing;
        }
        let top = self.footer_top(origin);
        let right = origin.x + self.measured.width;
        // The way on before the way back in the focus order: keys start on
        // the way on, which on the first page is the only way there is.
        if let Some((back, on)) = self.buttons.as_mut() {
            let width = on.size().width;
            on.interactions(Point::new(right - width, top), out);
            back.interactions(Point::new(origin.x, top), out);
        }
    }
}
