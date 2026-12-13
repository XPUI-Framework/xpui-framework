//! A selectable list drawn by the host's theme.

mod made;
mod row;

pub use row::ListRow;

use alloc::vec::Vec;
use core::ops::Range;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::view::{Interactions, Node, View};

/// A themed, selectable list filling the space it is given.
///
/// The theme owns row height, the selection highlight and pagination, so this
/// looks and behaves like the host's own lists. A list as long as its data
/// is made with `List::from` over a [`ForEach`](crate::ForEach): it makes
/// only the rows in sight.
///
/// ```rust
/// # use xpui::{List, ListRow};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Light }
/// # xpui::testing::install();
/// # let free = "182 KB";
/// # let _: List<Msg> =
/// List::new()
///     .push(ListRow::new("Frontlight").value("On").on_tap(Msg::Light))
///     .push(ListRow::new("Free Heap").value(free))
/// # ;
/// ```
pub struct List<'a, M> {
    /// The rows made as they are needed, ahead of `rows`: see `made.rs`.
    made: Option<made::Made<'a, M>>,
    rows: Vec<ListRow<'a, M>>,
    /// Explicit override; -1 means "let focus decide".
    selected: i32,
    /// Which row held focus at the last interactions walk, so `render` can
    /// highlight it without the screen tracking an index.
    focused_row: Option<usize>,
    measured: Size,
    /// Whether it makes only the rows in sight: rows it makes, inside a
    /// scroll view. Then its place among the lazy views the layout met, and
    /// the rows the walk found in sight, for the drawing.
    culls: bool,
    order: usize,
    sight: Option<Range<usize>>,
    /// Whether a row has a subtitle, as `measure` found: the rows it makes
    /// are not made again for it.
    tall: bool,
}

impl<M> Default for List<'_, M> {
    fn default() -> Self {
        List::new()
    }
}

impl<'a, M> List<'a, M> {
    /// An empty list with nothing selected.
    pub fn new() -> Self {
        List {
            made: None,
            rows: Vec::new(),
            selected: -1,
            focused_row: None,
            measured: Size::ZERO,
            culls: false,
            order: 0,
            sight: None,
            tall: false,
        }
    }

    /// Adds a row at the end.
    pub fn push(mut self, row: ListRow<'a, M>) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds every row of `rows`, in order.
    pub fn extend(mut self, rows: impl IntoIterator<Item = ListRow<'a, M>>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Highlights a row whenever none of the list's rows holds focus.
    ///
    /// A list whose rows carry messages is highlighted by whichever row holds
    /// focus, and focus wins. This is for rows nothing focuses: a list of
    /// read-outs, or a list while focus is on a control beside it. An index
    /// past the last row highlights nothing.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = i32::try_from(index).unwrap_or(-1);
        self
    }

    /// How many rows it holds.
    pub fn len(&self) -> usize {
        self.made.as_ref().map_or(0, |made| made.count) + self.rows.len()
    }

    /// Whether it holds no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a, M> List<'a, M> {
    /// Whether any row carries a subtitle, which makes the theme use its
    /// taller two-line row.
    /// The rows it makes are as tall as the first of them.
    fn has_subtitle(&self) -> bool {
        let made = self.made.as_ref().filter(|made| made.count > 0);
        made.is_some_and(|made| (made.make)(0).subtitle.is_some())
            || self.rows.iter().any(|row| row.subtitle.is_some())
    }

    /// Height of one row, as the active theme draws it.
    fn row_height(&self) -> i32 {
        Theme::metric(if self.tall {
            ThemeMetric::ListRowHeightWithSubtitle
        } else {
            ThemeMetric::ListRowHeight
        })
    }

    /// Distance from the top of one row to the top of the next, gap included.
    fn row_pitch(&self) -> i32 {
        self.row_height() + Theme::metric(ThemeMetric::ListRowGap)
    }
}

impl<'a, M> List<'a, M> {
    /// The row the theme should draw as selected: whichever holds focus, or
    /// the explicit override when a screen set one.
    /// The title of row `index`, for a toggle that reports itself (`inspect`).
    #[cfg(feature = "inspect")]
    pub(crate) fn row_title(&self, index: usize) -> &str {
        let made = self.made.as_ref().map_or(0, |made| made.count);
        index
            .checked_sub(made)
            .and_then(|index| self.rows.get(index))
            .map_or("", |row| &row.title)
    }

    fn highlighted(&self) -> i32 {
        match self.focused_row {
            Some(index) => i32::try_from(index).unwrap_or(-1),
            None => self.selected,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M: Clone> crate::view::engine::ANode<M> for List<'_, M> {}
impl<M: Clone> Node<M> for List<'_, M> {
    fn measure(&mut self, available: Size) {
        self.tall = self.has_subtitle();
        // Only as tall as the rows need, capped by what is offered. Claiming
        // the whole band would stop several lists sharing one screen, which is
        // what a sectioned screen is made of.
        let rows = self.len() as i32;
        let needed = (self.row_height() * rows
            + Theme::metric(ThemeMetric::ListRowGap) * (rows - 1).max(0))
        .max(0);
        self.measured = Size::exact(available.width, needed.min(available.height));
        self.culls = self.made.is_some() && crate::layout::lazy_stack::scrolled::get();
        if self.made.is_some() {
            self.order = crate::layout::lazy_stack::next_order();
        }
    }

    fn size(&self) -> Size {
        self.measured
    }

    /// Declares one interaction per interactive row, in order, so focus moves
    /// down the list exactly as it reads. Rows are uniform, so each rect is the
    /// same row height the theme draws with.
    ///
    /// Only rows that **fit** are declared. A list measured shorter than its
    /// rows — which `measure` allows, so several can share a screen — is drawn
    /// by the theme only as far as it fits. Declaring the rest would put touch
    /// targets over the chrome below and let focus walk onto rows that are
    /// never painted, so the highlight would simply vanish.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.focused_row = None;
        self.sight = None;
        let height = self.row_height().max(1);
        let pitch = self.row_pitch().max(1);
        let fit = match self.measured.height < height {
            true => 0,
            false => ((self.measured.height - height) / pitch + 1) as usize,
        };
        let rows = fit.min(self.len());
        if let Some((view, _)) = out.viewport().filter(|_| self.culls) {
            let band = self.rows_meeting(origin, view, rows);
            self.sight = Some(band.clone());
            self.declare_in_sight(origin, out, rows, band);
            return;
        }
        for index in 0..rows {
            self.declare(index, origin, out);
        }
    }

    fn render(&self, origin: Point) {
        crate::describe!("list", Rect { origin, size: self.measured }, "",
            "rows" => crate::host::inspect::Num::new(self.len() as i32).as_str(),
            "selected" => crate::host::inspect::Num::new(self.highlighted()).as_str());
        if self.made.is_some() {
            return self.render_made(origin);
        }
        Theme::draw_list(
            Rect {
                origin,
                size: self.measured,
            },
            self.rows.len(),
            self.highlighted(),
            &|index, field| self.rows.get(index).and_then(|row| row.field(field)),
        );
    }
}

impl<M> List<'_, M> {
    /// Draws a list that makes its rows: each row in sight, or every row,
    /// made in turn and drawn in its place.
    fn render_made(&self, origin: Point) {
        let (height, pitch) = (self.row_height(), self.row_pitch());
        let rows = self.sight.clone().unwrap_or(0..self.len());
        let highlighted = self.highlighted();
        for index in rows {
            let top = index as i32 * pitch;
            if top + height > self.measured.height {
                break;
            }
            let rect = Rect::exact(origin.x, origin.y + top, self.measured.width, height);
            let selected = if highlighted == index as i32 { 0 } else { -1 };
            if let Some(row) = self.row(index) {
                Theme::draw_list(rect, 1, selected, &|_, field| row.field(field));
            }
        }
    }
}

impl<M: Clone> View<M> for List<'_, M> {
    crate::view::primitive!(M);
}
