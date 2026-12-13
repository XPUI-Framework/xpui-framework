//! A list's rows made as they are needed: a [`List`] from a [`ForEach`].
//!
//! Inside a [`ScrollView`](crate::ScrollView) a frame makes only the rows in
//! sight, one at a time, and lets each go before the next: a list as long as
//! its data, in the memory of one row. Every row is as tall as the theme
//! draws one, so where each row is comes from its index alone; nothing is
//! measured. What the rows out of sight add to the focus order, the rows
//! with a message, is counted once a state, when the list is first laid
//! out, and kept with the place of the first row in sight, as a lazy stack
//! keeps its place: a frame then counts only the rows it scrolls past.

use alloc::boxed::Box;
use core::ops::Range;

use super::{List, ListRow};
use crate::geometry::{Point, Rect};
use crate::layout::ForEach;
use crate::layout::RING_REACH;
use crate::layout::lazy_stack::{Anchor, Key};
use crate::view::{InputMask, Interactions, Trigger};

/// A row of a list: one it made, or one it holds.
pub(super) enum Got<'r, 'a, M> {
    Made(ListRow<'a, M>),
    Kept(&'r ListRow<'a, M>),
}

impl<'a, M> core::ops::Deref for Got<'_, 'a, M> {
    type Target = ListRow<'a, M>;

    fn deref(&self) -> &ListRow<'a, M> {
        match self {
            Got::Made(row) => row,
            Got::Kept(row) => row,
        }
    }
}

/// The rows a list makes as they are needed: how many, and the closure that
/// makes the one at an index, counted from the first.
pub(super) struct Made<'a, M> {
    pub(super) count: usize,
    pub(super) make: Box<dyn Fn(usize) -> ListRow<'a, M> + 'a>,
}

/// A list of the rows `rows` makes, each made only while it is in sight.
///
/// Inside a [`ScrollView`](crate::ScrollView) a frame makes the rows in
/// sight and no others; anywhere else, every row, one at a time. Every row
/// is as tall as the first: a list made this way is two lines tall when its
/// first row has a subtitle. Rows [`push`](List::push)ed after it follow
/// its last.
///
/// ```rust
/// # use xpui::{ForEach, List, ListRow, ScrollView};
/// # #[derive(Clone)]
/// # enum Msg { Open(usize) }
/// # xpui::testing::install();
/// let titles = ["Fiction", "Poetry", "History"];
/// let links = List::from(ForEach::new(0..titles.len(), |index| {
///     ListRow::new(titles[index]).on_tap(Msg::Open(index))
/// }));
/// let _: ScrollView<Msg> = ScrollView::new(links);
/// ```
impl<'a, M, F> From<ForEach<Range<usize>, F>> for List<'a, M>
where
    F: Fn(usize) -> ListRow<'a, M> + 'a,
{
    fn from(rows: ForEach<Range<usize>, F>) -> Self {
        let (start, count, make) = (rows.items.start, rows.items.len(), rows.make);
        let make: Box<dyn Fn(usize) -> ListRow<'a, M> + 'a> =
            Box::new(move |row| make(start + row));
        List {
            made: Some(Made { count, make }),
            ..List::new()
        }
    }
}

impl<'a, M> List<'a, M> {
    /// Row `index`: made for it if it is one the list makes; `None` past
    /// the last row.
    pub(super) fn row(&self, index: usize) -> Option<Got<'_, 'a, M>> {
        let made = self.made.as_ref().map_or(0, |made| made.count);
        match &self.made {
            Some(rows) if index < made => Some(Got::Made((rows.make)(index))),
            _ => self.rows.get(index - made).map(Got::Kept),
        }
    }

    /// Whether row `index` takes focus: whether it has a message.
    fn stops_at(&self, index: usize) -> usize {
        self.row(index)
            .map_or(0, |row| usize::from(row.message.is_some()))
    }

    /// The focus stops of rows `from..to`.
    fn stops_in(&self, rows: Range<usize>) -> usize {
        rows.map(|index| self.stops_at(index)).sum()
    }

    /// What this list is known by from one frame to the next: its place
    /// among the lazy views the layout measured, its rows and its width.
    fn key(&self, rows: usize) -> Key {
        Key {
            order: self.order,
            start: 0,
            end: rows,
            width: self.measured.width,
        }
    }

    /// Declares the rows in sight, and the focused row when it is not, into
    /// `out`, counting the stops of every other without declaring them.
    /// `rows` is how many fit; `band` the rows in sight. Keeps where the first
    /// row in sight is in the focus order for the next frame.
    pub(super) fn declare_in_sight(
        &mut self,
        origin: Point,
        out: &mut Interactions<M>,
        rows: usize,
        band: Range<usize>,
    ) where
        M: Clone,
    {
        // Kept: the whole list's stops (`stops`), and a row (`first`) with
        // the stops before it (`top`). Counted again once a state.
        let key = self.key(rows);
        let mut place = Anchor::find(key).unwrap_or_else(|| {
            let mut place = Anchor::of(key);
            place.stops = self.stops_in(0..rows);
            place
        });
        let kept = usize::try_from(place.top).unwrap_or(0);
        let before = match band.start >= place.first {
            true => kept + self.stops_in(place.first..band.start),
            false => kept.saturating_sub(self.stops_in(band.start..place.first)),
        };
        let focus = out
            .focus_stop()
            .checked_sub(out.focusable_count())
            .filter(|&stop| stop < place.stops);
        // The focused row above those in sight: declared first, in its
        // place in the focus order.
        let mut declared = 0;
        if let Some(stop) = focus.filter(|&stop| stop < before) {
            out.skip(stop);
            self.declare(self.row_of(stop, band.start, before, false), origin, out);
            declared = stop + 1;
        }
        out.skip(before - declared);
        let mut through = before;
        for row in band.clone() {
            through += self.declare(row, origin, out);
        }
        declared = through;
        // The focused row below them.
        if let Some(stop) = focus.filter(|&stop| stop >= through) {
            out.skip(stop - through);
            self.declare(self.row_of(stop, band.end, through, true), origin, out);
            declared = stop + 1;
        }
        out.skip(place.stops.saturating_sub(declared));
        (place.first, place.top) = (band.start, i32::try_from(before).unwrap_or(0));
        place.keep();
    }

    /// The row whose stop is `stop`: looked for from row `from`, which has
    /// `stops` stops before it, down the list when `down`, else up it.
    fn row_of(&self, stop: usize, from: usize, stops: usize, down: bool) -> usize {
        let (mut row, mut count) = (from, stops);
        if down {
            while row < self.len() {
                let here = self.stops_at(row);
                if here > 0 && count == stop {
                    return row;
                }
                count += here;
                row += 1;
            }
            return row.saturating_sub(1);
        }
        while row > 0 {
            row -= 1;
            count -= self.stops_at(row);
            if self.stops_at(row) > 0 && count == stop {
                return row;
            }
        }
        0
    }

    /// Declares row `index`, at its place from `origin`, if it has a
    /// message. Returns its focus stops: 1 when it had one, else 0.
    pub(super) fn declare(
        &mut self,
        index: usize,
        origin: Point,
        out: &mut Interactions<M>,
    ) -> usize
    where
        M: Clone,
    {
        let (height, pitch) = (self.row_height().max(1), self.row_pitch().max(1));
        let Some(message) = self.row(index).and_then(|row| row.message.clone()) else {
            return 0;
        };
        let top = origin.y + index as i32 * pitch;
        let rect = Rect::exact(origin.x, top, self.measured.width, height);
        if out.declare(rect, InputMask::DEFAULT, Trigger::Message(message)) {
            self.focused_row = Some(index);
        }
        1
    }

    /// The rows that meet `view`, the scroll view's viewport, from the list
    /// at `origin`, with a ring's reach either side: of the first `rows`.
    pub(super) fn rows_meeting(&self, origin: Point, view: Rect, rows: usize) -> Range<usize> {
        let pitch = self.row_pitch().max(1);
        let top = view.y() - RING_REACH - origin.y;
        let bottom = (view.bottom() + RING_REACH).saturating_sub(origin.y);
        let first = usize::try_from(top / pitch).unwrap_or(0).min(rows);
        let end = usize::try_from(bottom.saturating_add(pitch - 1) / pitch)
            .unwrap_or(0)
            .clamp(first, rows);
        first..end
    }
}
