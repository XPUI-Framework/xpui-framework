//! The toolbar: buttons borrowed from the screen, and the room they leave
//! the bar's title and detail.

use super::{fresh, shown};
use crate::screen::navigation::NavigationScreen;
use crate::testing;
use crate::view::InputMask;
use crate::widgets::{PushButton, Text};

/// At 480 px a root bar with toolbar buttons keeps its detail: a title too
/// long for the room left beside the buttons is cut, not the detail
/// dropped, as the screen standards write a bar (bold label, then detail).
#[test]
fn beside_a_toolbar_a_long_title_is_cut_and_the_detail_kept() {
    fresh();
    let buttons = [1, 2, 3].map(|n| PushButton::new("?", n));
    let screen = NavigationScreen::new(Text::new("x"))
        // 77 characters of 6 px: wider than the room beside the toolbar.
        .title("A title far too long to fit beside anything in the bar, on any panel at all")
        .detail("8 catalogs")
        .toolbar(buttons);
    let (lines, _) = shown(screen);
    // The toolbar starts at 308 (see above), so the bar has 308 - 8 - 16.
    let toolbar = 308 - crate::screen::navigation::bar::GAP;
    let detail = testing::ops_log()
        .iter()
        .find_map(|op| match op {
            testing::DrawOp::Text { origin, text, .. } if text == "8 catalogs" => Some(origin.x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the whole detail is drawn: {lines:?}"));
    // "8 catalogs" is 60 wide, and ends at the room's end.
    assert_eq!(detail + 60, toolbar, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("text        (16,19) \"A title")),
        "the title, cut, still leads: {lines:?}"
    );
}

/// A toolbar made by a method that borrows the screen: the buttons and the
/// iterator that makes them live as long as the body, with no `use<>` to
/// keep them from borrowing it.
#[test]
fn a_toolbar_takes_buttons_borrowed_from_the_screen() {
    struct Shelf {
        actions: Vec<(String, u8)>,
        editing: bool,
    }
    impl Shelf {
        fn buttons(&self) -> impl Iterator<Item = PushButton<'_, u8>> {
            self.actions
                .iter()
                .filter(|_| self.editing)
                .map(|(title, message)| PushButton::new(title.as_str(), *message))
        }

        fn body(&self) -> NavigationScreen<'_, u8> {
            NavigationScreen::new(Text::new("x")).toolbar(self.buttons())
        }
    }
    fresh();
    let shelf = Shelf {
        actions: vec![("Add".into(), 1), ("Remove".into(), 2)],
        editing: true,
    };
    let (lines, out) = shown(shelf.body());
    for title in ["\"Add\"", "\"Remove\""] {
        assert!(lines.iter().any(|line| line.contains(title)), "{lines:?}");
    }
    let focusable = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .count();
    assert_eq!(focusable, 2, "both buttons are stops");
}
