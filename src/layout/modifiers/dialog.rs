//! A confirmation dialog laid over a view while it is presented.

use alloc::string::String;

use crate::layout::Modifiers;
use crate::view::{Element, View};
use crate::widgets::Modal;

/// A view with a [`Modal::confirm`] over it while the screen presents one.
///
/// Built by [`confirmation_dialog`](crate::Modifiers::confirmation_dialog).
/// The dialog centres itself on the panel and captures input while it is up.
/// Put it on the screen's root view, so it draws over the bar and the hints
/// too.
///
/// ```rust
/// # use xpui::{Modifiers, NavigationScreen, Text};
/// # #[derive(Clone)]
/// # enum Msg { Answer(usize), Keep }
/// # xpui::testing::install();
/// # let asking = true;
/// NavigationScreen::new(Text::new("Board")).confirmation_dialog(
///     asking,
///     "Start a New Game?",
///     ["New Game", "Keep Playing"],
///     Msg::Answer,
///     Msg::Keep,
/// );
/// ```
pub struct ConfirmationDialog<V, M> {
    child: V,
    modal: Option<Modal<M>>,
}

impl<V, M: Clone> ConfirmationDialog<V, M> {
    /// `child`, with the dialog over it while `presented` holds.
    pub(crate) fn new<S: Into<String>>(
        child: V,
        presented: bool,
        title: impl Into<String>,
        choices: impl IntoIterator<Item = S>,
        on_select: fn(usize) -> M,
        on_dismiss: M,
    ) -> Self {
        let modal = presented.then(|| {
            Modal::confirm(title, choices)
                .on_select(on_select)
                .on_dismiss(on_dismiss)
        });
        ConfirmationDialog { child, modal }
    }
}

impl<V: Element<M>, M: Clone + 'static> View for ConfirmationDialog<V, M> {
    type Message = M;

    /// The dialog laid over the child, after it, so its capture discards
    /// what the child declared. It centres itself on the panel, wherever
    /// the child is.
    fn body(self) -> impl Element<M> {
        self.child.overlay(self.modal)
    }
}
