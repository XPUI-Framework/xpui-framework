//! Content cut into pages that fit the screen, turned by swipe, key or tap.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;

use crate::geometry::{Point, Rect, Size};
use crate::layout::{across, end_outline};
use crate::view::engine::Seal;
use crate::view::{InputMask, Interactions, Node, Stacking, Trigger, View};
use crate::widgets::controls::bar_height;
use crate::widgets::{BackArrow, Button, ButtonStyle};

/// Which page is showing, shared between a screen and its [`PagedView`].
///
/// The screen keeps one in its state and hands a clone to the view each
/// frame. The view writes back how many pages its content made, so the
/// screen can turn pages from `on_swipe` or `on_key` without knowing where
/// they break: [`next`](Paging::next) stops at the last.
///
/// ```rust
/// # use xpui::Paging;
/// let paging = Paging::new();
/// assert_eq!((paging.page(), paging.count()), (0, 1));
/// assert!(!paging.next(), "one page: there is no next");
/// assert_eq!(paging.page(), 0);
/// ```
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
/// the focus order, the one that cannot turn idle, without its capsule. The
/// page number goes in the bar: hand it the same [`Paging`] with
/// [`NavigationScreen::paging`](crate::NavigationScreen::paging).
///
/// ```rust
/// # use xpui::{PagedView, Paging, Text};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Back, On }
/// let paging = Paging::new();
/// # let _: PagedView<Msg> =
/// PagedView::new(paging.clone(), 8, (1..=40).map(|number| Text::new(xpui::join!("Row ", number))))
///     .turns(Msg::Back, Msg::On)
/// # ;
/// ```
pub struct PagedView<'a, M> {
    paging: Paging,
    spacing: i32,
    items: Vec<Box<dyn Node<M> + 'a>>,
    /// The messages that turn back and on, and what builds the arrows that
    /// send them: named only by [`turns`](PagedView::turns), so a paged view
    /// without them links no button.
    turns: Option<(M, M, BuildArrows<M>)>,
    buttons: Option<Box<dyn Node<M> + 'a>>,
    /// The items showing: the first, and the one after the last.
    shown: (usize, usize),
    measured: Size,
}

impl<'a, M: Clone + 'static> PagedView<'a, M> {
    /// `items`, `spacing` apart, on the page `paging` says.
    pub fn new<V: View<M> + 'a>(
        paging: Paging,
        spacing: i32,
        items: impl IntoIterator<Item = V>,
    ) -> Self {
        let items = items
            .into_iter()
            .map(|item| Node::into_box(item.lower(crate::view::engine::Seal)))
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
        self.turns = Some((previous, next, arrows));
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
            .map_or(0, |buttons| buttons.size().height);
        origin.y + self.measured.height - height
    }
}

#[cfg(not(feature = "engine"))]
impl<M: Clone + 'static> crate::view::engine::ANode<M> for PagedView<'_, M> {}
impl<M: Clone + 'static> Node<M> for PagedView<'_, M> {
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
        if let (true, Some((previous, next, arrows))) = (turning, &self.turns) {
            let ends = (page == 0, page + 1 >= count);
            self.buttons = Some(arrows(previous, next, available, ends));
        }
        self.shown = shown;
        self.measured = Size::new(width, available.height.max(0));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn stacking(&self) -> Stacking {
        Stacking::FLEXIBLE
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
        if let Some(buttons) = &self.buttons {
            buttons.render(Point::new(origin.x, self.footer_top(origin)));
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        // Swipes first, over the whole view: a swipe has no position, and the
        // first claim on the screen takes it.
        if let (Some((previous, next, _)), true) = (&self.turns, self.buttons.is_some()) {
            let area = Rect {
                origin,
                size: self.measured,
            };
            // On, the way the host moves a selection forward; at either end
            // the swipe is still held, by a region with no message, so it
            // turns nothing rather than walking the focus.
            let (page, count) = self.paging.state();
            let (on, back) = match crate::host::Input::swipe_moves_selection() {
                true => (InputMask::SWIPE_DOWN, InputMask::SWIPE_UP),
                false => (InputMask::SWIPE_UP, InputMask::SWIPE_DOWN),
            };
            let turn = |turns: bool, message: &M| match turns {
                true => Trigger::Message(message.clone()),
                false => Trigger::Back,
            };
            out.declare_watched(area, on, turn(page + 1 < count, next));
            out.declare_watched(area, back, turn(page > 0, previous));
        }
        let mut y = origin.y;
        let (start, end) = self.shown;
        let spacing = self.spacing;
        for item in &mut self.items[start..end] {
            item.interactions(Point::new(origin.x, y), out);
            y += item.size().height + spacing;
        }
        let top = self.footer_top(origin);
        if let Some(buttons) = self.buttons.as_mut() {
            buttons.interactions(Point::new(origin.x, top), out);
        }
    }
}

impl<M: Clone + 'static> View<M> for PagedView<'_, M> {
    crate::view::primitive!(M);
}

/// What builds the arrows from the two messages, the room offered, and
/// whether the page is the first and the last.
type BuildArrows<M> = fn(&M, &M, Size, (bool, bool)) -> Box<dyn Node<M>>;

/// The two arrow buttons under the items: the way back at the leading edge,
/// the way on at the trailing one. One node holding both, laid out as the
/// stacks it stands for would lay them, so it draws and declares the same.
struct Arrows<B> {
    back: B,
    on: B,
    width: i32,
    /// Whether the page is the first and the last: the arrow that cannot
    /// turn is idle, and focus does not land on it.
    ends: (bool, bool),
}

/// The arrows for `previous` and `next`, measured in `available`. The one
/// that cannot turn, at the first or the last page, is drawn without its
/// capsule and idle; both stay in the focus order, so Confirm held on one
/// keeps turning and stays at the end.
fn arrows<M: Clone + 'static>(
    previous: &M,
    next: &M,
    available: Size,
    ends: (bool, bool),
) -> Box<dyn Node<M>> {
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
        View::lower(
            Button::label(arrow.mark(), message.clone()).style(style),
            Seal,
        )
    };
    let mut row = Arrows {
        back: arrow(false, previous, ends.0),
        on: arrow(true, next, ends.1),
        width: 0,
        ends,
    };
    row.measure(available);
    Box::new(row)
}

#[cfg(not(feature = "engine"))]
impl<B: Node<M>, M> crate::view::engine::ANode<M> for Arrows<B> {}
impl<B: Node<M>, M> Node<M> for Arrows<B> {
    /// The way on across `available`, as a row with a spacer before it; the
    /// way back in the size that makes, as the row laid behind it.
    fn measure(&mut self, available: Size) {
        across::enter(true);
        self.on.measure(available);
        across::leave();
        let on = self.on.size();
        self.width = available.width.max(on.width);
        across::enter(true);
        self.back.measure(Size::new(self.width, on.height));
        across::leave();
    }

    fn size(&self) -> Size {
        Size::new(self.width, self.on.size().height)
    }

    /// The way back first, as the row behind.
    fn render(&self, origin: Point) {
        end_outline();
        self.back.render(origin);
        end_outline();
        let on = self.width - self.on.size().width;
        self.on.render(origin.offset(on, 0));
    }

    /// The way on first, so keys start on it, which on the first page is the
    /// only way there is. The one that cannot turn is idle.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let on = self.width - self.on.size().width;
        let start = out.declared();
        self.on.interactions(origin.offset(on, 0), out);
        if self.ends.1 {
            out.mark_from(start, InputMask::IDLE, false);
        }
        let start = out.declared();
        self.back.interactions(origin, out);
        if self.ends.0 {
            out.mark_from(start, InputMask::IDLE, false);
        }
    }
}
