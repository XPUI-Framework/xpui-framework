//! A confirmation dialog laid over a view while it is presented.

use alloc::string::String;

use crate::geometry::{Point, Size};
use crate::host::Renderer;
use crate::view::{Interactions, View};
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
    pub fn new<S: Into<String>>(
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

impl<V: View<M>, M: Clone> View<M> for ConfirmationDialog<V, M> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        if let Some(modal) = self.modal.as_mut() {
            modal.measure(Renderer::screen_size());
        }
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        if let Some(modal) = &self.modal {
            modal.render(Point::ORIGIN);
        }
    }

    /// After the child, so the dialog's capture discards what the child
    /// declared.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        if let Some(modal) = self.modal.as_mut() {
            modal.interactions(Point::ORIGIN, out);
        }
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}
