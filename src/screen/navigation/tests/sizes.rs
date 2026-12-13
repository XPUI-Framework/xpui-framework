//! A screen on the readers' panels, landscape and portrait.

use super::{RULED_TOP, fresh, placed, probe, shown};
use crate::geometry::Rect;
use crate::screen::navigation::NavigationScreen;
use crate::testing::{self, BUTTON_HINTS_HEIGHT, SCREEN_WIDTH, SIDE_PADDING, VERTICAL_SPACING};
use crate::widgets::{BarButton, Rectangle};

/// The rule spans the panel, the toolbar keeps to its right edge, the hint
/// centres under the content, and the content takes what is left, at
/// 1448×1072 and at 1072×1448 as on the fake's own 480×800.
#[test]
fn a_screen_fills_a_landscape_and_a_portrait_panel() {
    for (width, height) in [(1448, 1072), (1072, 1448)] {
        fresh();
        testing::set_panel(width, height);
        let screen = NavigationScreen::new(probe(Rectangle::new()))
            .title("Shelf")
            .detail("3 of 7")
            .toolbar([BarButton::help(1u8)])
            .hint("Tap a cell");
        let (lines, _) = shown(screen);
        let has = |line: String| assert!(lines.contains(&line), "{line} in {lines:?}");
        has(format!("rect        (0,57 {width}x1) filled"));
        // As far in from the right as on 480: 16 px of side and the button.
        has(format!(
            "shape       ({},17 23x23) circle stroke=2",
            width - (SCREEN_WIDTH - 433)
        ));
        let bottom = height - BUTTON_HINTS_HEIGHT;
        has(format!(
            "text        ({},{}) \"Tap a cell\" font=1004 regular",
            (width - 50) / 2,
            bottom - 9 - 14
        ));
        let content = Rect::new(
            SIDE_PADDING,
            RULED_TOP,
            width - 2 * SIDE_PADDING,
            bottom - RULED_TOP - 14 - 9 - VERTICAL_SPACING,
        );
        assert_eq!(placed(), content, "{width}x{height}");
    }
}
