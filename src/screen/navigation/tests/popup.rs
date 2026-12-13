//! A popup over a pushed screen, and the way back it leaves.

use super::{fresh, shown};
use crate::screen::navigation::NavigationScreen;
use crate::testing;
use crate::view::Trigger;
use alloc::vec::Vec;

/// A popup with a Cancel takes every control behind it out of reach, but
/// not the back arrow: the arrow is the Back key drawn, and with both
/// reachable a screen can leave in one Back while its work runs.
#[test]
fn a_popup_with_a_cancel_leaves_the_back_arrow_in_reach() {
    fresh();
    testing::set_can_go_back(true);
    let screen = NavigationScreen::new(crate::widgets::Button::new("Behind", 1u8))
        .title("Book")
        .popup(Some(
            crate::Popup::new("Downloading")
                .progress(40)
                .cancel("Cancel", 2u8),
        ));
    let (_, out) = shown(screen);
    assert!(out.has_captured());
    let triggers: Vec<_> = out
        .items()
        .iter()
        .map(|item| match item.trigger {
            Trigger::Back => 0,
            Trigger::Message(message) => message,
            _ => 99,
        })
        .collect();
    assert_eq!(
        triggers,
        [0, 2],
        "the arrow and the Cancel, not the button behind"
    );
}
