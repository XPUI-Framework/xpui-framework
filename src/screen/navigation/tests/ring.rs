//! The ring round the first row of a scrolling content, under the rule.

use super::{RULE, fresh, shown};
use crate::geometry::Rect;
use crate::layout::{Modifiers, ScrollView, VStack};
use crate::screen::driver::Driver;
use crate::screen::navigation::NavigationScreen;
use crate::screen::navigation::bar::RULE_GAP;
use crate::testing::{self, DrawOp};
use crate::widgets::Text;

/// Decision 12: nothing touches the rule, focus rings included. The focused
/// first row of a scroll view has its ring drawn whole, inside the clip, and
/// both the ring and the clip stay `RULE_GAP` clear under the rule. Below,
/// where more rows wait, the clip ends at the view: no cut row shows past it.
#[test]
fn the_first_rows_ring_is_whole_and_clear_of_the_rule() {
    fresh();
    let rows = (0..40).map(|number| Text::new("A row").on_tap(number).focus_ring());
    let (lines, _) = shown(NavigationScreen::new(ScrollView::new(
        VStack::new(16).extend(rows),
    )));
    assert!(lines.contains(&RULE.into()), "{lines:?}");
    // The rule is the row at 57.
    let clear = 57 + 1 + RULE_GAP;
    let ops = testing::ops_log();
    let clip = ops.iter().find_map(|op| match op {
        DrawOp::Clip(Some(rect)) => Some(*rect),
        _ => None,
    });
    let ring = ops.iter().find_map(|op| match op {
        DrawOp::Shape { rect, .. } => Some(*rect),
        _ => None,
    });
    let (Some(clip), Some(ring)) = (clip, ring) else {
        panic!("a clip and a ring: {lines:?}");
    };
    assert!(ring.y() >= clear, "the ring under the rule: {lines:?}");
    assert!(clip.y() >= clear, "the clip under the rule: {lines:?}");
    let whole = |inner: Rect| inner.y() >= clip.y() && inner.bottom() <= clip.bottom();
    assert!(whole(ring), "the ring inside the clip: {lines:?}");
    let view = testing::CONTENT_BOTTOM - crate::layout::RING_REACH - RULE_GAP;
    assert_eq!(clip.bottom(), view, "{lines:?}");
}

/// Rows walked by key through a scroll view.
struct Rows;

impl crate::Screen for Rows {
    type Message = u8;

    fn body(&self) -> impl crate::View<u8> {
        let rows = (0..40).map(|number| Text::new("A row").on_tap(number).focus_ring());
        NavigationScreen::new(ScrollView::new(VStack::new(16).extend(rows)))
    }

    fn update(&mut self, _message: u8) {}
}

/// Focus scrolling brings the ring's reach into view, not only its row:
/// mid-list the clip is the viewport, so a row brought just to its edge had
/// its ring cut there (7 px of it, seen in a landscape catalog list). Walked
/// down and back up, every ring drawn lies inside the clip, on both readers'
/// panels and the fake's. Under the ring: the highlight lies inside the row.
#[test]
fn every_ring_walked_to_is_drawn_whole_inside_the_clip() {
    for (width, height) in [(480, 800), (800, 480), (1072, 1448), (1448, 1072)] {
        fresh();
        crate::layout::set_theme_style(crate::layout::SelectionStyle::ring());
        testing::set_panel(width, height);
        let mut runtime = crate::screen::Runtime::new(Rows);
        runtime.render();
        for key in [crate::host::Key::Down; 39]
            .into_iter()
            .chain([crate::host::Key::Up; 39])
        {
            testing::press(key);
            runtime.run_loop();
            let before = testing::ops_log().len();
            runtime.render();
            let ops = testing::ops_log().split_off(before);
            let clip = ops.iter().find_map(|op| match op {
                DrawOp::Clip(Some(rect)) => Some(*rect),
                _ => None,
            });
            let ring = ops.iter().find_map(|op| match op {
                DrawOp::Shape {
                    rect,
                    stroke: Some(_),
                    ..
                } => Some(*rect),
                _ => None,
            });
            let (Some(clip), Some(ring)) = (clip, ring) else {
                panic!("a clip and a ring at {width}x{height}");
            };
            let focus = runtime.focused_index();
            assert!(
                ring.y() >= clip.y() && ring.bottom() <= clip.bottom(),
                "row {focus} at {width}x{height}: ring {ring:?} cut by clip {clip:?}"
            );
        }
    }
}
