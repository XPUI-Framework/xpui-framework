//! Containers that size and position other views.

mod for_each;
pub mod grid;
pub(crate) mod layer;
pub mod placement;
#[macro_use]
mod macros;
mod modifiers;
mod padding;
mod scroll;
mod spacer;
mod stack;
mod view_that_fits;
mod zstack;

pub use for_each::ForEach;
pub use grid::{Grid, GridCell};
#[cfg(any(test, feature = "testing"))]
pub(crate) use modifiers::clear_selection_style;
pub use modifiers::{
    Adjustable, BackTap, CONTROL_SPACING, Compressible, ConfirmationDialog, Decorated, Flexible,
    FocusMark, FocusRing, Focused, Frame, FrameFill, FrameMin, Hidden, MaxWidth, Modifiers,
    Overlay, PaddingCentred, PaddingFraction, Paint, Report, Selected, SelectedIn, SelectionStyle,
    SelectionStyled, Tappable, set_selection_style,
};
pub(crate) use modifiers::{RING_REACH, mark_selected, touch_area};
pub use padding::Padding;
pub use scroll::{ScrollView, UNBOUNDED};
pub use spacer::Spacer;
pub use stack::{Alignment, HStack, KeepRoom, VStack};
pub use view_that_fits::ViewThatFits;
pub use zstack::{Alignment2D, ZStack};
