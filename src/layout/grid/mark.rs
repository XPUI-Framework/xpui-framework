//! The mark a grid draws on its selected cell, when asked to draw one.

use super::{Build, Cells, Grid, Lines};
use crate::geometry::{Insets, Point, Rect};
use crate::host::Shape;
use crate::layout::mark_selected;
use crate::view::Node;

/// Clear space between a mark and any rule of the grid: nothing touches a
/// separator.
const CLEAR: i32 = 2;

impl<M, V: Node<M>> Grid<'_, M, V> {
    /// Marks the [`selection`](Grid::selection) in the
    /// [`SelectionStyle`](crate::SelectionStyle) in force: a fill behind the
    /// cell's view and an outline over it.
    ///
    /// The style is the app's, or one set round the grid with
    /// [`selection_style`](crate::Modifiers::selection_style); the
    /// highlight unless either is. The cell's closure still sees
    /// [`GridCell::selected`](super::GridCell::selected), for art of its
    /// own. The mark follows a rect unless the style names a shape, reaches
    /// at most half the gap between cells, and keeps 2 pixels clear of every
    /// rule, inside the cell where a rule meets or crosses it.
    pub fn mark_selection(mut self) -> Self {
        self.paint = Cells::draw_marked;
        self
    }
}

impl Cells {
    /// The grid at `origin`, the selected cell's fill behind every cell,
    /// which never overlap, and its outline over the grid.
    fn draw_marked(&self, origin: Point, build: &dyn Build) {
        let board = self.board(origin);
        let marked = self
            .selection
            .filter(|&index| index < self.count)
            .map(|index| {
                let (_, at) = self.cell_at(board, index);
                let bounds = Rect {
                    origin: at,
                    size: self.cell_size,
                };
                (bounds, self.reach(index))
            });
        if let Some((bounds, reach)) = marked {
            mark_selected(bounds, Shape::Rect, reach, true);
        }
        self.draw(origin, build);
        if let Some((bounds, reach)) = marked {
            mark_selected(bounds, Shape::Rect, reach, false);
        }
    }

    /// How far outside cell `index` its mark may reach on each side.
    fn reach(&self, index: usize) -> Insets {
        let (row, column) = (index / self.used, index % self.used);
        let (across, down) = self.spacing;
        let (left, right) = self.room(column, self.used, self.cell_size.width, across);
        let (top, bottom) = self.room(row, self.rows(), self.cell_size.height, down);
        Insets {
            top,
            right,
            bottom,
            left,
        }
    }

    /// The room before and after cell `index` of `cells` along an axis of
    /// cells `size` long, `gap` apart: half the gap, or up to 2 pixels short
    /// of the rule there, which may reach into the cell.
    fn room(&self, index: usize, cells: usize, size: i32, gap: i32) -> (i32, i32) {
        let start = index as i32 * (size + gap);
        let end = start + size;
        let rule = |boundary: usize| {
            let lines = self.lines?;
            let width = lines.width(boundary, cells);
            (width > 0).then(|| {
                let at = Lines::offset(boundary, cells, size, gap, width);
                (at, at + width)
            })
        };
        let before = rule(index).map_or(gap / 2, |(_, after)| start - after - CLEAR);
        let after = rule(index + 1).map_or(gap / 2, |(at, _)| at - end - CLEAR);
        (before, after)
    }
}

#[cfg(test)]
mod tests;
