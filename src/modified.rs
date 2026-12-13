//! What a modifier or a builder returns: SwiftUI's `ModifiedContent`, one
//! type per wrapper.
//!
//! An app writes the chain, never these names: `.border(1)` is a
//! [`Bordered`], `.frame(..)` a [`Framed`], `.padding(12)` a [`Padding`].
//! They are public so that a type can be named where one is asked for, and
//! kept here rather than at the crate root, which holds what an app writes.
//!
//! ```rust
//! use xpui::modified::Bordered;
//! use xpui::{Modifiers, Text};
//!
//! # xpui::testing::install();
//! let title: Bordered<_> = Modifiers::<()>::border(Text::new("Library"), 1);
//! # let _ = title;
//! ```

pub use crate::layout::modifiers::{
    Adjustable, BackTap, Bordered, BoundedFrame, Compressible, ConfirmationDialog, Decorated,
    EdgeBordered, FixedFrame, Flexible, FocusMark, FocusRing, Focused, Framed, Overlay, Selected,
    SelectedIn, SelectionStyled, Stroked, Tappable,
};
pub use crate::layout::padding::Padding;
pub use crate::layout::stack::KeepRoom;
pub use crate::view::mapped::Mapped;
pub use crate::widgets::sized_canvas::SizedCanvas;
