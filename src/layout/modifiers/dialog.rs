//! A confirmation dialog laid over a view while it is presented.

use alloc::borrow::Cow;

use crate::layout::Modifiers;
use crate::view::{Scrim, View};
use crate::widgets::Modal;

/// A view with a [`Modal::confirm`] over it while the screen presents one.
///
/// Built by [`confirmation_dialog`](crate::Modifiers::confirmation_dialog).
/// The dialog centres itself on the panel and captures input while it is up.
/// Put it on the screen's root view, so it draws over the bar and the hints
/// too.
///
/// ```rust
/// # use xpui::{Modifiers, NavigationScreen, Scrim, Text};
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
/// )
/// .scrim(Scrim::Dim);
/// ```
pub struct ConfirmationDialog<'a, V, M> {
    child: V,
    modal: Option<Modal<'a, M>>,
}

impl<'a, V, M: Clone> ConfirmationDialog<'a, V, M> {
    /// `child`, with the dialog over it while `presented` holds.
    pub(crate) fn new<S: Into<Cow<'a, str>>>(
        child: V,
        presented: bool,
        title: impl Into<Cow<'a, str>>,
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

    /// Sets how the whole panel behind the dialog is painted, as
    /// [`Modal::scrim`] does: left as it was ([`Scrim::None`]) unless this
    /// is called.
    pub fn scrim(mut self, scrim: Scrim) -> Self {
        self.modal = self.modal.map(|modal| modal.scrim(scrim));
        self
    }
}

impl<V: View<M>, M: Clone + 'static> View<M> for ConfirmationDialog<'_, V, M> {
    /// The dialog laid over the child, after it, so its capture discards
    /// what the child declared. It centres itself on the panel, wherever
    /// the child is.
    fn body(self) -> impl View<M> {
        self.child.overlay(self.modal)
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::{Point, Size};
    use crate::testing;
    use crate::view::Node;
    use crate::{Modifiers, NATURAL, Text};

    /// A confirmation dialog dims the panel behind it when asked to, as a
    /// [`Modal`](crate::Modal) does, and leaves it as it was otherwise.
    #[test]
    fn a_confirmation_dialog_dims_the_panel_when_asked() {
        use crate::Scrim;
        use crate::testing::{DrawOp, RectKind};
        for (scrim, dimmed) in [(Scrim::Dim, true), (Scrim::None, false)] {
            testing::install();
            testing::reset();
            let mut view = testing::lower(
                Modifiers::<u8>::frame(Text::new("x"), NATURAL.width(50).height(50))
                    .confirmation_dialog(
                        true,
                        "Restart?",
                        ["Restart", "Keep"],
                        |index| index as u8,
                        7,
                    )
                    .scrim(scrim),
            );
            view.measure(Size::new(300, 300));
            view.render(Point::ORIGIN);
            let scrims = testing::ops_log()
                .into_iter()
                .filter(|op| {
                    matches!(
                        op,
                        DrawOp::Rect {
                            kind: RectKind::Scrim,
                            ..
                        }
                    )
                })
                .count();
            assert_eq!(scrims > 0, dimmed, "{scrim:?}");
        }
    }
}
