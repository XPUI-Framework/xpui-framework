//! A column that builds only the rows in sight: [`LazyVStack`].

mod anchors;
pub(crate) mod scrolled;
#[cfg(test)]
mod tests;

pub(crate) use anchors::{Anchor, Key, begin_layout, changed, next_order};

use core::ops::Range;

use super::RING_REACH;
use super::stack::across;
use crate::geometry::{Point, Rect, Size};
use crate::layout::ForEach;
use crate::view::engine::Seal;
use crate::view::{Interactions, NO_FOCUS, Node, Resume, View};

/// Rows top to bottom, of which only those in sight are built: a list as
/// long as its data, in the memory of one row.
///
/// Its rows are a [`ForEach`] over a range of indices. Inside a
/// [`ScrollView`](crate::ScrollView) a frame builds each row in sight, one at
/// a time, and drops it before the next; rows out of sight are neither built
/// nor declared nor drawn. Anywhere else every row is built, one at a time.
///
/// ```rust
/// # use xpui::{ForEach, LazyVStack, Modifiers, ScrollView, Text, CONTROL_SPACING};
/// # #[derive(Clone)]
/// # enum Msg { Open(usize) }
/// # xpui::testing::install();
/// let titles = ["Dune", "Hyperion", "Neuromancer"];
/// let books = LazyVStack::new(
///     CONTROL_SPACING,
///     ForEach::new(0..titles.len(), |index| {
///         Text::new(titles[index]).on_tap(Msg::Open(index)).focus_ring()
///     }),
/// );
/// let _: ScrollView<Msg> = ScrollView::new(books);
/// ```
///
/// A row is its index: focus and a tap name it wherever the list is
/// scrolled, so every row has the first row's focus stops (a test build
/// checks). Rows line up at the leading edge. After a change of state the
/// next frame measures every row again, one at a time.
pub struct LazyVStack<F> {
    spacing: i32,
    rows: Range<usize>,
    make: F,
    /// What each row is offered: what the stack was.
    offer: Size,
    /// Whether it builds only the rows in sight: inside a scroll view.
    culls: bool,
    /// Where its rows are this frame.
    place: Anchor,
    /// The band a row must meet to be in sight, from the stack's top, and
    /// the focused row: what the walk found, for the drawing.
    band: (i32, i32),
    focused: Option<usize>,
    /// Where the walk was when it reached the first row.
    resume: Resume,
    /// Its place among the lazy stacks the layout measured: with a row's
    /// index, what a view in it that comes into sight is known by.
    order: usize,
}

impl<F> LazyVStack<F> {
    /// `rows`, `spacing` pixels apart, each built only while it is in sight.
    pub fn new<V>(spacing: i32, rows: ForEach<Range<usize>, F>) -> Self
    where
        F: Fn(usize) -> V,
    {
        LazyVStack {
            spacing,
            rows: rows.items,
            make: rows.make,
            offer: Size::ZERO,
            culls: false,
            place: Anchor::default(),
            band: (0, 0),
            focused: None,
            resume: Resume::default(),
            order: 0,
        }
    }

    fn count(&self) -> usize {
        self.rows.len()
    }

    /// What this stack is known by from one frame to the next: `order`, its
    /// place among the lazy stacks the layout measured, its rows and the
    /// width it is laid out in.
    fn key(&self, order: usize) -> Key {
        Key {
            order,
            start: self.rows.start,
            end: self.rows.end,
            width: self.offer.width,
        }
    }

    /// Row `row`, counted from the first, built and measured: the one slot
    /// every pass builds its rows in. One copy of a row's code, not one in
    /// each pass.
    #[inline(never)]
    fn built<M, V>(&self, row: usize) -> impl Node<M>
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        let mut node = View::lower((self.make)(self.rows.start + row), Seal);
        across::enter(false);
        node.measure(self.offer);
        node
    }

    fn height<M, V>(&self, row: usize) -> i32
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        self.built::<M, V>(row).size().height
    }

    /// Every row measured, one at a time: the stack's height, its widest
    /// row, and how many focus stops a row has, from the first. The row kept
    /// as first in sight is the one now where it was, so a frame after a
    /// change of state looks for the rows in sight from there.
    #[inline(never)]
    fn measure_all<M, V>(&self, key: Key) -> Anchor
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        let was = Anchor::kept(key).map_or(0, |kept| kept.top);
        let mut place = Anchor::of(key);
        for row in 0..self.count() {
            let mut node = self.built::<M, V>(row);
            if row == 0 {
                let mut table = Interactions::new(NO_FOCUS);
                node.interactions(Point::ORIGIN, &mut table);
                place.stops = table.focusable_count();
            }
            let size = node.size();
            if place.height <= was {
                (place.first, place.top) = (row, place.height);
            }
            // Saturating: a row offered an unbounded height may report one,
            // and a few of those must not wrap into a negative.
            place.height = place
                .height
                .saturating_add(size.height)
                .saturating_add(self.spacing);
            if node.stacking().counts_across {
                place.widest = place.widest.max(size.width);
            }
        }
        place.height = (place.height - self.spacing).max(0);
        place
    }

    /// The band rows must meet to be in sight, from the stack's top: the
    /// viewport and a ring's reach either side, or everything.
    fn sight(&self, origin: Point, viewport: Option<(Rect, i32)>) -> (i32, i32) {
        match viewport.filter(|_| self.culls) {
            Some((view, _)) => (
                view.y() - RING_REACH - origin.y,
                (view.bottom() + RING_REACH).saturating_sub(origin.y),
            ),
            None => (i32::MIN, i32::MAX),
        }
    }

    /// The first row whose bottom is below `above`, and where it starts:
    /// found from the row kept, going back over the rows scrolled back past
    /// and on over those scrolled past. The row count when every row is
    /// above.
    ///
    /// The row kept may be that count, with where a row after the last would
    /// start: a stack scrolled out of sight above keeps its end. Taken as the
    /// last row instead, at that same top, every row would start a row lower
    /// on each frame, over the views below the stack.
    fn first_below<M, V>(&self, above: i32) -> (usize, i32)
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        let count = self.count();
        let (mut row, mut top) = (self.place.first.min(count), self.place.top);
        while row > 0 && top > above {
            row -= 1;
            top -= self.height::<M, V>(row) + self.spacing;
        }
        while row < count {
            let height = self.height::<M, V>(row);
            if top.saturating_add(height) > above {
                break;
            }
            top += height + self.spacing;
            row += 1;
        }
        (row, top)
    }

    /// Where row `row` starts, from a row `from` that starts at `top`.
    fn top_of<M, V>(&self, row: usize, from: usize, top: i32) -> i32
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        match row < from {
            true => (row..from).fold(top, |at, row| at - self.height::<M, V>(row) - self.spacing),
            false => (from..row).fold(top, |at, row| {
                at.saturating_add(self.height::<M, V>(row))
                    .saturating_add(self.spacing)
            }),
        }
    }

    /// Builds row `row` at `top` and walks it into `out`, after counting the
    /// stops of the rows from `next` up to it; drawn too when `drawing`.
    /// Returns its height.
    fn walk<M, V>(
        &self,
        (row, top): (usize, i32),
        origin: Point,
        out: &mut Interactions<M>,
        next: &mut usize,
        drawing: bool,
    ) -> i32
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        out.skip((row - *next) * self.place.stops);
        *next = row + 1;
        let before = out.focusable_count();
        let mut node = self.built::<M, V>(row);
        let at = Point::new(origin.x, origin.y + top);
        crate::view::appear::enter_row(self.order, self.rows.start + row);
        node.interactions(at, out);
        crate::view::appear::leave_row();
        self.check_stops(row, out.focusable_count() - before, out.counts());
        if drawing {
            crate::layout::end_outline();
            node.render(at);
            out.forget();
        }
        node.size().height
    }

    /// Holds a test to the rule a row's identity rests on: every row has the
    /// stops the first has.
    fn check_stops(&self, row: usize, stops: usize, counts: bool) {
        #[cfg(any(test, feature = "testing"))]
        assert!(
            !counts || stops == self.place.stops,
            "row {row} of a LazyVStack has {stops} focus stops and its first has {}: every row \
             needs the same number, or focus on one row lands on another",
            self.place.stops,
        );
        let _ = (row, stops, counts);
    }

    /// Walks the rows that meet the band, and the focused row when it does
    /// not, into `out`; draws them too when `drawing`. Every row it passes
    /// over counts its stops without declaring them. Returns the first row
    /// in sight and where it starts.
    fn pass<M, V>(&self, origin: Point, out: &mut Interactions<M>, drawing: bool) -> (usize, i32)
    where
        F: Fn(usize) -> V,
        V: View<M>,
    {
        let count = self.count();
        let (first, top) = self.first_below::<M, V>(self.band.0);
        let mut next = 0;
        let walk = |at, out: &mut Interactions<M>, next: &mut usize| {
            self.walk::<M, V>(at, origin, out, next, drawing)
        };
        if let Some(row) = self.focused.filter(|&row| row < first) {
            walk((row, self.top_of::<M, V>(row, first, top)), out, &mut next);
        }
        let (mut end, mut bottom) = (first, top);
        while end < count && bottom < self.band.1 {
            bottom = bottom
                .saturating_add(walk((end, bottom), out, &mut next))
                .saturating_add(self.spacing);
            end += 1;
        }
        if let Some(row) = self.focused.filter(|&row| row >= end) {
            walk((row, self.top_of::<M, V>(row, end, bottom)), out, &mut next);
        }
        out.skip((count - next) * self.place.stops);
        across::leave();
        (first, top)
    }
}

#[cfg(not(feature = "engine"))]
impl<M, F, V> crate::view::engine::ANode<M> for LazyVStack<F>
where
    F: Fn(usize) -> V,
    V: View<M>,
{
}
impl<M, F, V> Node<M> for LazyVStack<F>
where
    F: Fn(usize) -> V,
    V: View<M>,
{
    fn measure(&mut self, available: Size) {
        self.offer = available;
        self.culls = scrolled::get();
        self.order = anchors::next_order();
        let key = self.key(self.order);
        self.place = match Anchor::find(key) {
            Some(place) => place,
            None => {
                let place = self.measure_all::<M, V>(key);
                place.keep();
                place
            }
        };
        across::leave();
    }

    fn size(&self) -> Size {
        Size::new(self.place.widest, self.place.height)
    }

    fn render(&self, origin: Point) {
        let mut replay = Interactions::resumed(self.resume);
        self.pass::<M, V>(origin, &mut replay, true);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.resume = out.resume();
        let (count, stops) = (self.count(), self.place.stops);
        let focused = out
            .focus_stop()
            .checked_sub(out.focusable_count())
            .filter(|_| stops > 0)
            .map(|stop| stop / stops)
            .filter(|&row| row < count);
        self.focused = focused;
        self.band = self.sight(origin, out.viewport());
        (self.place.first, self.place.top) = self.pass::<M, V>(origin, out, false);
        self.place.keep();
    }
}

impl<M, F, V> View<M> for LazyVStack<F>
where
    F: Fn(usize) -> V,
    V: View<M>,
{
    crate::view::primitive!(M);
}
