//! Containers that size and position other views.

mod for_each;
pub mod grid;
pub(crate) mod layer;
mod lazy_row;
pub(crate) mod lazy_stack;
pub mod placement;
#[macro_use]
mod macros;
#[doc = include_str!("modifiers/modifiers.md")]
pub(crate) mod modifiers;
pub(crate) mod padding;
mod scroll;
mod shared;
mod spacer;
pub(crate) mod stack;
mod view_that_fits;
mod zstack;

pub use for_each::ForEach;
pub use grid::{Columns, Grid, GridCell};
pub(crate) use lazy_row::{Cells, LazyRow, Lent};
pub use lazy_stack::LazyVStack;
#[doc(hidden)]
pub use modifiers::Rest;
#[cfg(any(test, feature = "testing"))]
pub(crate) use modifiers::clear_selection_style;
pub(crate) use modifiers::fixed_axes;
#[cfg(test)]
pub(crate) use modifiers::set_theme_style;
pub(crate) use modifiers::{
    AROUND, Fill, RING_REACH, half_width, hidden, line_width, mark_behind, mark_over,
    mark_selected, tap_only, touch_area,
};
pub(crate) use modifiers::{Adjustable, Compressible, FixedFrame, Framed, Tappable};
pub use modifiers::{
    CONTROL_SPACING, Description, Frame, INFINITY, Modifiers, NATURAL, Paint, SelectionStyle,
};
pub(crate) use modifiers::{claim_outline, end_outline};
pub(crate) use padding::Padding;
pub use scroll::ScrollView;
pub(crate) use shared::shared;
pub use spacer::Spacer;
pub(crate) use stack::across;
pub(crate) use stack::across::get as stack_runs_across;
pub use stack::{Alignment, HStack, VStack};
pub use view_that_fits::ViewThatFits;
pub use zstack::{Alignment2D, ZStack};
