//! A row of equal cells, each composed when it is measured, walked or drawn
//! and dropped after: the row keeps what it was offered, never its cells.
//!
//! Laid out as an [`HStack`](super::HStack) of flexible children, centred
//! across, in a [`frame_min`](super::Modifiers::frame_min) as tall as it
//! must be: each cell offered an equal share of what the gaps leave. A
//! control's focus is learned as it declares and drawn later by the same
//! nodes, so drawing walks each cell again first, from where the row's own
//! walk reached it, into a table thrown away after.

use core::cell::Cell;
use core::mem::forget;

use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Resume, Stacking, View};

/// The cells of a [`LazyRow`]: cell `index` composed.
pub(crate) trait Cells<M> {
    fn cell(&mut self, index: usize) -> impl View<M> + '_;
}

/// `count` cells, `gap` pixels apart, the row at least `least` tall.
pub(crate) struct LazyRow<C> {
    count: i32,
    gap: i32,
    least: i32,
    /// What each cell is offered: the share, and the row's height.
    offer: Size,
    /// The cells' widths and gaps, and the tallest cell.
    measured: Size,
    /// Where the row's walk was when it reached the first cell.
    resume: Resume,
    /// Taken while a pass composes them: drawing has only `&self`.
    cells: Cell<Option<C>>,
}

impl<C> LazyRow<C> {
    pub(crate) fn new(cells: C, count: usize, gap: i32, least: i32) -> Self {
        LazyRow {
            count: count as i32,
            gap,
            least,
            offer: Size::ZERO,
            measured: Size::ZERO,
            resume: Resume::default(),
            cells: Cell::new(Some(cells)),
        }
    }

    /// Composes each cell, measures it against the share and places it from
    /// `origin`, the cells centred in the row and each centred across them,
    /// then walks it into `out` and, when
    /// `drawing`, draws it and forgets what it declared. Returns the widths
    /// and gaps it laid out and the tallest cell.
    #[inline(never)]
    fn pass<M>(&self, origin: Point, mut out: Option<&mut Interactions<M>>, drawing: bool) -> Size
    where
        C: Cells<M>,
    {
        let Some(mut cells) = self.cells.take() else {
            return Size::ZERO;
        };
        let (mut left, mut tallest) = (origin.x, 0);
        let row = self.measured.height;
        let top = origin.y + ((self.least - row) / 2).max(0);
        for index in 0..self.count as usize {
            let mut cell = View::lower(cells.cell(index), Seal);
            cell.measure(self.offer);
            let size = cell.size();
            let at = Point::new(left, top + ((row - size.height) / 2).max(0));
            if let Some(out) = out.as_deref_mut() {
                cell.interactions(at, out);
                if drawing {
                    cell.render(at);
                    out.forget();
                }
            }
            left += size.width + self.gap;
            tallest = tallest.max(size.height);
        }
        // What it replaces is the `None` taken above: nothing to drop.
        forget(self.cells.replace(Some(cells)));
        Size::new((left - origin.x - self.gap).max(0), tallest)
    }
}

#[cfg(not(feature = "engine"))]
impl<M, C: Cells<M>> crate::view::engine::ANode<M> for LazyRow<C> {}
impl<M, C: Cells<M>> Node<M> for LazyRow<C> {
    fn measure(&mut self, available: Size) {
        let count = self.count;
        let gaps = self.gap * (count - 1).max(0);
        let share = match count {
            0 => 0,
            _ => (available.width - gaps).max(0) / count,
        };
        self.offer = Size::new(share, available.height);
        self.measured = self.pass::<M>(Point::ORIGIN, None, false);
    }

    fn size(&self) -> Size {
        Size::new(self.measured.width, self.measured.height.max(self.least))
    }

    fn render(&self, origin: Point) {
        let mut replay = Interactions::resumed(self.resume);
        self.pass(origin, Some(&mut replay), true);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.resume = out.resume();
        self.pass(origin, Some(out), false);
    }
}

impl<M, C: Cells<M>> View<M> for LazyRow<C> {
    crate::view::primitive!(M);
}

/// A node borrowed for one pass: measured, drawn and walked where it is
/// kept, so a composition built again each pass reuses it rather than
/// copying it.
pub(crate) struct Lent<'a, N: ?Sized>(pub(crate) &'a mut N);

#[cfg(not(feature = "engine"))]
impl<M, N: Node<M> + ?Sized> crate::view::engine::ANode<M> for Lent<'_, N> {}
impl<M, N: Node<M> + ?Sized> Node<M> for Lent<'_, N> {
    fn measure(&mut self, available: Size) {
        self.0.measure(available);
    }

    fn size(&self) -> Size {
        self.0.size()
    }

    fn render(&self, origin: Point) {
        self.0.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.0.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.0.stacking()
    }
}

impl<M, N: Node<M> + ?Sized> View<M> for Lent<'_, N> {
    crate::view::primitive!(M);
}
