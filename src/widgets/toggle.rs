//! A boolean setting.

use alloc::borrow::Cow;

use crate::layout::{Description, Modifiers};
use crate::view::View;
use crate::widgets::{List, ListRow};

/// A boolean setting, drawn as a row whose value reads as one of two words.
///
/// The theme draws no switch graphic. It renders through the theme's list, so
/// it is identical whether it stands alone or sits in a [`List`].
///
/// ```rust
/// # use xpui::Toggle;
/// # #[derive(Clone, Copy)]
/// # enum Msg { Hyphenation(bool) }
/// # xpui::testing::install();
/// # let on = false;
/// Toggle::new("Hyphenation", on, "On", "Off")
///     .on_change(Msg::Hyphenation);
/// ```
pub struct Toggle<'a, M> {
    list: List<'a, M>,
    on: bool,
    row: Option<ListRow<'a, M>>,
}

impl<'a, M: Clone> Toggle<'a, M> {
    /// A row labelled `label`, reading `on_label` or `off_label` for `on`.
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        on: bool,
        on_label: impl Into<Cow<'a, str>>,
        off_label: impl Into<Cow<'a, str>>,
    ) -> Self {
        Toggle {
            list: List::new(),
            on,
            row: Some(ListRow::toggle(label, on, on_label, off_label)),
        }
    }

    /// Sends `make(next_state)` when tapped or confirmed.
    ///
    /// The framework flips the value, so the screen never writes
    /// `!self.something`.
    pub fn on_change(mut self, make: fn(bool) -> M) -> Self {
        let next = !self.on;
        if let Some(row) = self.row.take() {
            self.list = List::new().push(row.on_tap(make(next)));
        }
        self
    }

    /// Consumes the builder into the row, for putting several in one [`List`].
    ///
    /// The row carries no message, so give it one with
    /// [`ListRow::on_tap`]. `None` once [`on_change`](Toggle::on_change) has
    /// taken the row.
    pub fn into_row(mut self) -> Option<ListRow<'a, M>> {
        self.row.take()
    }
}

impl<M: Clone + 'static> View<M> for Toggle<'_, M> {
    fn body(self) -> impl View<M> {
        let list = match self.row {
            Some(row) => List::new().push(row),
            None => self.list,
        };
        let state = if self.on { "on" } else { "off" };
        // The row's title is kept only where a report reads it.
        #[cfg(feature = "inspect")]
        let title = list.row_title(0);
        #[cfg(not(feature = "inspect"))]
        let title = "";
        let report = Description::new("toggle", title).state("state", state);
        list.describe(report)
    }
}
