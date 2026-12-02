//! Views a whole screen is made of: a bar of destinations, pages of content,
//! the empty and loading states, and the status line.

mod paged_view;
mod placeholder;
mod status_text;
mod tab_bar;

pub use paged_view::{PagedView, Paging};
pub use placeholder::{ContentUnavailable, LoadingView};
pub use status_text::{ClockFormat, StatusText};
pub use tab_bar::TabBar;

#[cfg(test)]
mod tests;
