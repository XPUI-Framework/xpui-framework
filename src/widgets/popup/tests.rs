use super::*;
use crate::testing;
use crate::view::Interactions;

/// The draw calls since the last reset, one line each.
fn lines() -> alloc::vec::Vec<alloc::string::String> {
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

/// Where `popup` goes, measured.
fn placed<Progress: sealed::Bar>(popup: Popup<'static, Progress>) -> Rect {
    let mut drawn = popup.laid_out();
    Node::<()>::measure(&mut drawn, Renderer::screen_size());
    super::place(&drawn.text, drawn.alignment, Size::ZERO)
}

/// Drawn at once and handed to the panel, before `show` returns: the rim,
/// the panel, the message in paper; and the repaint asked for only when the
/// handle goes.
#[test]
fn show_draws_the_popup_and_refreshes_the_panel_before_returning() {
    testing::install();
    testing::reset();
    let shown = Popup::new("Downloading").show();
    assert_eq!(testing::refreshes(), 1);
    let drawn = lines();
    assert!(drawn[0].contains("fill white"), "{drawn:?}");
    assert!(drawn[1].ends_with("rounded=6 fill"), "in ink: {drawn:?}");
    let texts: alloc::vec::Vec<_> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            testing::DrawOp::Text { text, ink, .. } => Some((text, ink)),
            _ => None,
        })
        .collect();
    assert_eq!(texts, [("Downloading".into(), Ink::White)]);
    assert_eq!(
        testing::updates(),
        0,
        "nothing repaints until the work is done"
    );
    shown.hide();
    assert_eq!(testing::updates(), 1, "hidden: the screen paints again");
}

/// Centred, sized to its line, its top 16.5 % down the 800 px panel: under
/// the bar, in the content.
#[test]
fn by_default_it_is_centred_and_near_the_top_of_the_content() {
    testing::install();
    testing::reset();
    let area = crate::screen::content_area(true);
    let panel = placed(Popup::new("Downloading"));
    let line = crate::Font::ui().text_width("Downloading");
    assert_eq!(panel.width(), line + 2 * (MARGIN_X + RIM));
    assert_eq!(
        panel.height(),
        crate::Font::ui().line_height() + 2 * (MARGIN_Y + RIM)
    );
    assert_eq!(panel.y(), 800 * 165 / 1000);
    assert!(panel.y() >= area.y());
    assert!((panel.x() - area.x() - (area.right() - panel.right())).abs() <= 1);
}

/// Where the bar reaches lower than 16.5 % of the screen, the popup starts
/// under it, at the content's top.
#[test]
fn it_never_rises_over_the_bar() {
    testing::install();
    testing::reset();
    testing::set_panel(800, 240);
    let area = crate::screen::content_area(true);
    assert!(area.y() > 240 * 165 / 1000);
    assert_eq!(placed(Popup::new("Opening")).y(), area.y());
}

/// `align` places it in the content as an overlay is placed: in the middle,
/// or at the foot, in a corner.
#[test]
fn align_moves_it_in_the_content() {
    testing::install();
    testing::reset();
    let area = crate::screen::content_area(true);
    let middle = placed(Popup::new("Saving").align(Alignment2D::CENTER));
    assert!((middle.y() - area.y() - (area.bottom() - middle.bottom())).abs() <= 1);
    let corner = placed(Popup::new("Saving").align(Alignment2D::BOTTOM_TRAILING));
    assert_eq!(
        (corner.right(), corner.bottom()),
        (area.right(), area.bottom())
    );
    assert_eq!(
        placed(Popup::new("Saving").align(Alignment2D::TOP)),
        placed(Popup::new("Saving"))
    );
}

/// A message wider than the content is cut to it, on one line.
#[test]
fn a_long_message_is_cut_to_the_content() {
    testing::install();
    testing::reset();
    let area = crate::screen::content_area(true);
    let long = "Opening a catalog whose title runs on far past the width of any panel";
    let panel = placed(Popup::new(long));
    assert_eq!((panel.x(), panel.width()), (area.x(), area.width()));
    assert_eq!(
        panel.height(),
        crate::Font::ui().line_height() + 2 * (MARGIN_Y + RIM)
    );
}

/// It declares nothing, so a tap reaches whatever is under it.
#[test]
fn it_takes_no_input() {
    testing::install();
    testing::reset();
    let mut popup = Popup::new("Downloading").progress(10).laid_out();
    Node::<()>::measure(&mut popup, Renderer::screen_size());
    let mut out = Interactions::new(0);
    Node::<()>::interactions(&mut popup, Point::ORIGIN, &mut out);
    assert!(out.items().is_empty());
    assert!(!out.has_captured(), "a tap goes through it");
}

/// The bar sits in the bottom margin, as wide as the message, its share
/// filled in paper; a new share draws the popup alone again and refreshes.
#[test]
fn the_bar_fills_its_share_and_redraws_the_popup_alone() {
    testing::install();
    testing::reset();
    let mut shown = Popup::new("Downloading").progress(25).show();
    let line = crate::Font::ui().text_width("Downloading");
    let bar = |drawn: &[alloc::string::String]| drawn.last().cloned().unwrap_or_default();
    let quarter = bar(&lines());
    assert!(
        quarter.contains(&alloc::format!("{}x{BAR}", line / 4)),
        "{quarter}"
    );
    assert!(quarter.contains("filled background"), "{quarter}");
    testing::reset();
    shown.progress(150);
    assert_eq!(testing::refreshes(), 1);
    let again = lines();
    assert_eq!(again.len(), 5, "rim, panel, message, track, bar: {again:?}");
    assert!(
        bar(&again).contains(&alloc::format!("{line}x{BAR}")),
        "full past 100"
    );
    assert_eq!(testing::updates(), 0);
    drop(shown);
    assert_eq!(testing::updates(), 1, "dropped: the screen paints again");
}

/// A share past 100 is a full bar, given when it is built as when it moves.
#[test]
fn a_bar_past_a_hundred_is_full() {
    testing::install();
    testing::reset();
    let _shown = Popup::new("Downloading").progress(150).show();
    let line = crate::Font::ui().text_width("Downloading");
    let drawn = lines();
    let bar = drawn.last().cloned().unwrap_or_default();
    assert!(bar.contains(&alloc::format!("{line}x{BAR}")), "{bar}");
}

/// With no bar, nothing is drawn under the message.
#[test]
fn without_progress_no_bar_is_drawn() {
    testing::install();
    testing::reset();
    let _shown = Popup::new("Downloading").show();
    assert_eq!(lines().len(), 3, "rim, panel, message: {:?}", lines());
}

/// A cancel button makes the panel taller by itself and a margin, and as
/// wide as the wider of it and the message; centred under the message, it alone takes input, focused, and Back or a tap
/// outside sends its message.
#[test]
fn a_cancel_button_goes_under_the_message_and_takes_the_input() {
    testing::install();
    testing::reset();
    let mut popup = Popup::new("Downloading").cancel("Cancel", 7u8).laid_out();
    Node::<u8>::measure(&mut popup, Renderer::screen_size());
    let under = sealed::Cancel::<u8>::size(&popup.cancel);
    let panel = super::place(&popup.text, popup.alignment, under);
    let plain = placed(Popup::new("Downloading"));
    let line = crate::Font::ui().text_width("Downloading");
    assert_eq!(panel.width(), line.max(under.width) + EDGES);
    assert_eq!(
        (panel.y(), panel.height()),
        (plain.y(), plain.height() + under.height)
    );
    let height = crate::widgets::controls::bar_height();
    assert_eq!(under.height, height + MARGIN_Y);
    let mut out = Interactions::new(0);
    Node::<u8>::interactions(&mut popup, Point::ORIGIN, &mut out);
    assert!(out.has_captured(), "nothing behind it is reachable");
    assert_eq!(out.dismissal(), Some(&7), "Back sends its message");
    let [button] = out.items() else {
        panic!("one control: {}", out.items().len())
    };
    let middle = panel.x() + panel.width() / 2;
    assert_eq!(button.rect.x() + button.rect.width() / 2, middle);
    assert_eq!(button.rect.height(), height);
    assert_eq!(button.rect.bottom(), panel.bottom() - RIM - MARGIN_Y);
    assert!(popup.cancel.focused, "it holds the focus");
}

/// The whole track is outlined a pixel wide in paper, then the share filled
/// over it, also in paper: an empty bar still shows where it runs.
#[test]
fn the_whole_track_is_outlined_before_the_share_is_filled() {
    testing::install();
    testing::reset();
    let _shown = Popup::new("Downloading").progress(0).show();
    let line = crate::Font::ui().text_width("Downloading");
    let ops = testing::ops_log();
    let track = ops.iter().position(|op| {
        matches!(op, testing::DrawOp::Shape {
            rect, shape: Shape::Rect, stroke: Some(1), ink: Ink::White
        } if rect.width() == line && rect.height() == BAR)
    });
    let track = track.expect("the track is outlined in paper");
    let filled = ops
        .iter()
        .rposition(|op| matches!(op, testing::DrawOp::Rect { rect, .. } if rect.height() == BAR));
    assert!(filled.is_some_and(|at| at > track), "then filled: {ops:?}");
}

/// The bar and the cancel button under it never touch: 2 pixels clear at
/// least, the button's mark drawn as the button.
#[test]
fn the_bar_is_clear_of_the_cancel_button() {
    testing::install();
    testing::reset();
    let mut popup = Popup::new("Downloading")
        .progress(50)
        .cancel("Cancel", 7u8)
        .laid_out();
    Node::<u8>::measure(&mut popup, Renderer::screen_size());
    let mut out = Interactions::new(0);
    Node::<u8>::interactions(&mut popup, Point::ORIGIN, &mut out);
    testing::reset();
    Node::<u8>::render(&popup, Point::ORIGIN);
    let shapes: alloc::vec::Vec<(Rect, Ink, Option<i32>)> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            testing::DrawOp::Shape {
                rect, ink, stroke, ..
            } => Some((rect, ink, stroke)),
            _ => None,
        })
        .collect();
    let track = shapes
        .iter()
        .find(|(_, ink, stroke)| *ink == Ink::White && *stroke == Some(1));
    let mark = shapes.iter().find(|(_, ink, _)| *ink == Ink::LightGrey);
    let (Some((track, ..)), Some((mark, ..))) = (track, mark) else {
        panic!("a track and a marked button: {shapes:?}")
    };
    assert!(mark.y() - track.bottom() >= 2, "{track:?} over {mark:?}");
}

/// A popup shown while another is still on the panel, no paint between,
/// papers over the first's panel, rim and all, before it draws: a narrower
/// one leaves nothing of the first. After a paint there is none to cover.
#[test]
fn a_popup_shown_over_another_papers_over_it_first() {
    testing::install();
    testing::reset();
    let wide = placed(Popup::new("Connecting to Wi-Fi"));
    Popup::new("Connecting to Wi-Fi").show().hide();
    let from = testing::ops_log().len();
    Popup::new("Loading").show().hide();
    let paper = alloc::format!(
        "rect        ({},{} {}x{}) filled background",
        wide.x(),
        wide.y(),
        wide.width(),
        wide.height()
    );
    let drawn = lines();
    assert_eq!(drawn[from], paper, "{drawn:?}");
    assert!(drawn[from + 1].contains("fill white"), "then the new one");
    crate::host::chrome::clear_needs_paint();
    let from = testing::ops_log().len();
    Popup::new("Loading").show().hide();
    let drawn = lines();
    assert!(
        drawn[from].contains("fill white"),
        "nothing to cover: {drawn:?}"
    );
}

/// A new message is the popup alone put up again where it was, the old one
/// papered over first, on the panel at once; a bar keeps its share.
#[test]
fn a_new_message_puts_the_popup_up_again_where_it_was() {
    testing::install();
    for at in [Alignment2D::TOP, Alignment2D::BOTTOM] {
        testing::reset();
        let mut shown = Popup::new("Connecting to Wi-Fi").align(at).show();
        let before = testing::ops_log().len();
        shown.message("Saving");
        let after = &lines()[before..];
        // The old panel papered over, then the new one's rim, where `at` puts it.
        let rect = |popup| {
            let at: Rect = placed(popup);
            alloc::format!("{},{} {}x{}", at.x(), at.y(), at.width(), at.height())
        };
        let old = rect(Popup::new("Connecting to Wi-Fi").align(at));
        assert!(after[0].contains(&old), "{at:?}: {after:?}");
        let new = rect(Popup::new("Saving").align(at));
        assert!(after[1].contains(&new), "{at:?}: {after:?}");
        assert!(
            after.iter().any(|line| line.contains("Saving")),
            "{after:?}"
        );
        assert_eq!(testing::refreshes(), 2);
    }
    // With a bar, the bar is kept as it was: only an inspected build says so.
    #[cfg(feature = "inspect")]
    {
        testing::reset();
        let mut shown = Popup::new("Downloading").progress(40).show();
        shown.message("Unpacking");
        assert!(
            testing::descriptions()
                .iter()
                .any(|it| it.label == "Unpacking" && it.prop("progress") == Some("40"))
        );
    }
}

/// A Cancel keeps the bar's back arrow in reach, in the first pass and in
/// the one that collects only what a capture leaves: the arrow is the Back
/// key drawn. A way back the panel covers goes, as everything behind it.
#[test]
fn a_cancel_leaves_the_back_arrow_reachable() {
    use crate::view::{InputMask, Trigger};
    testing::install();
    testing::reset();
    let mut popup = Popup::new("Downloading").cancel("Cancel", 7u8).laid_out();
    Node::<u8>::measure(&mut popup, Renderer::screen_size());
    let under = sealed::Cancel::<u8>::size(&popup.cancel);
    let panel = super::place(&popup.text, popup.alignment, under);
    let arrow = Rect::new(0, 0, 40, 40);
    let hidden = Rect::new(panel.x(), panel.y(), 10, 10);
    for mut out in [Interactions::new(0), Interactions::capturing(0)] {
        out.declare(arrow, InputMask::TAP, Trigger::Back);
        out.declare(hidden, InputMask::TAP, Trigger::Back);
        out.declare(
            Rect::new(0, 60, 40, 40),
            InputMask::DEFAULT,
            Trigger::Message(3),
        );
        Node::<u8>::interactions(&mut popup, Point::ORIGIN, &mut out);
        assert!(out.has_captured());
        assert_eq!(out.dismissal(), Some(&7), "Back still sends its message");
        let [back, button] = out.items() else {
            panic!("the arrow and the button: {}", out.items().len())
        };
        assert!(matches!(back.trigger, Trigger::Back));
        assert_eq!(back.rect, arrow);
        assert!(matches!(button.trigger, Trigger::Message(7)));
        assert!(popup.cancel.focused, "the button holds the focus");
    }
}
