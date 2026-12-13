//! One row of a themed list.

use alloc::borrow::Cow;

use crate::host::RowField;

/// One row: a title, and optionally a subtitle beneath it and a value on the
/// right.
///
/// Each text is borrowed for the frame, or owned when made for it.
///
/// ```rust
/// # use xpui::{List, ListRow};
/// # #[derive(Clone)]
/// # enum Msg { OpenWifi }
/// # xpui::testing::install();
/// let row = ListRow::new("Wi-Fi").subtitle("Home").value("On").on_tap(Msg::OpenWifi);
/// assert_eq!(row.value_text(), Some("On"));
/// let _: List<Msg> = List::new().push(row);
/// ```
pub struct ListRow<'a, M> {
    pub(super) title: Cow<'a, str>,
    pub(super) subtitle: Option<Cow<'a, str>>,
    pub(super) value: Option<Cow<'a, str>>,
    /// Sent when the row is tapped or activated with Confirm. A row without
    /// one is a read-out and never takes focus.
    pub(super) message: Option<M>,
}

impl<'a, M> ListRow<'a, M> {
    /// A one-line row reading `title`, with no message.
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        ListRow {
            title: title.into(),
            subtitle: None,
            value: None,
            message: None,
        }
    }

    /// Makes the row interactive: tapping it, or focusing it and pressing
    /// Confirm, sends `message`.
    pub fn on_tap(mut self, message: M) -> Self {
        self.message = Some(message);
        self
    }

    /// A boolean setting: a row whose value reads as one of two words.
    ///
    /// The theme draws no switch graphic. Put it in the screen's
    /// [`List`](crate::List) like any other row, so the theme marks the
    /// focused one.
    ///
    /// Both words are supplied by the caller because they vary by setting
    /// (On/Off, Show/Hide) and only the caller can translate them.
    ///
    /// ```rust
    /// # use xpui::ListRow;
    /// # xpui::testing::install();
    /// # let on = true;
    /// # let _: ListRow<'_, ()> =
    /// ListRow::toggle("Hyphenation", on, "On", "Off")
    /// # ;
    /// ```
    pub fn toggle(
        title: impl Into<Cow<'a, str>>,
        on: bool,
        on_label: impl Into<Cow<'a, str>>,
        off_label: impl Into<Cow<'a, str>>,
    ) -> Self {
        let value = if on {
            on_label.into()
        } else {
            off_label.into()
        };
        ListRow::new(title).value(value)
    }

    /// Secondary text below the title.
    ///
    /// Every row in the list gets taller when any row has one.
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Right-aligned text, for the current setting of an option row.
    pub fn value(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The right-hand value as text, if the row has one.
    ///
    /// Mainly for tests: the theme reads a row's fields for itself.
    pub fn value_text(&self) -> Option<&str> {
        self.value.as_deref()
    }

    pub(super) fn field(&self, field: RowField) -> Option<&str> {
        match field {
            RowField::Title => Some(&self.title),
            RowField::Subtitle => self.subtitle.as_deref(),
            RowField::Value => self.value.as_deref(),
        }
    }
}
