//! The rules a grid draws between its cells.

use super::Cells;
use crate::geometry::Rect;

/// The rules a grid draws between its cells.
#[derive(Copy, Clone)]
pub(super) struct Lines {
    pub(super) minor: i32,
    pub(super) every: usize,
    pub(super) major: i32,
    /// Draws them: named only by [`grid_lines`](super::Grid::grid_lines),
    /// so a grid without rules links none of their code.
    pub(super) draw: fn(&Cells, Lines, Rect),
}

impl Lines {
    /// The width of the rule at `boundary` of `cells`, 0 for none.
    pub(super) fn width(self, boundary: usize, cells: usize) -> i32 {
        let major = boundary == 0 || boundary == cells || boundary.is_multiple_of(self.every);
        if major { self.major } else { self.minor }
    }

    /// Where the rule at `boundary` starts along an axis of `cells` cells of
    /// `size` with `gap` between, from where the cells start: centred in the
    /// gap, the outer two outside the cells.
    pub(super) fn offset(boundary: usize, cells: usize, size: i32, gap: i32, width: i32) -> i32 {
        let edge = boundary as i32 * (size + gap);
        match boundary {
            0 => -width,
            _ if boundary == cells => edge - gap,
            _ => edge - (gap - gap / 2) - width / 2,
        }
    }
}
