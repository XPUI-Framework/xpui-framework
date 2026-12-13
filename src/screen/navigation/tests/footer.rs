//! The line under the content, behind a dialog.

use super::{fresh, shown};
use crate::layout::Modifiers;
use crate::screen::navigation::NavigationScreen;
use crate::widgets::{Button, Text};

/// A button in the footer is behind a dialog the content holds: dead, as
/// the bar is, so only the dialog's choices answer.
#[test]
fn a_dialog_in_the_content_leaves_a_footer_button_dead() {
    fresh();
    let content = Text::new("Board").confirmation_dialog(
        true,
        "Start Over?",
        ["Yes", "No"],
        |index| index as u8,
        9,
    );
    let screen = NavigationScreen::new(content).footer(Button::new("Done", 5));
    let (_, out) = shown(screen);
    let sent: Vec<u8> = out
        .items()
        .iter()
        .filter_map(|item| item.trigger.resolve(item.rect, item.rect.x()))
        .collect();
    assert_eq!(sent, [0, 1], "only the dialog's choices: {sent:?}");
}
