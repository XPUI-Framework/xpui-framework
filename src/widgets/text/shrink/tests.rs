//! What a shrinking text measures and draws, against the fake's faces: the
//! title 10 px a character and 24 high, the interface face 6 and 17, the
//! small one 5 and 14.

use crate::geometry::{Point, Size};
use crate::host::{Font, FontStyle};
use crate::testing::{self, DrawOp};
use crate::view::Node;
use crate::widgets::text::Text;

/// What `text` measures at `width`, and each run it draws: its words, the
/// font's id and its style.
fn drawn(text: &mut Text, width: i32) -> (Size, Vec<(String, i32, FontStyle)>) {
    testing::install();
    testing::reset();
    Node::<()>::measure(text, Size::new(width, 100));
    Node::<()>::render(text, Point::ORIGIN);
    let runs = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Text {
                text, font, style, ..
            } => Some((text, font, style)),
            _ => None,
        })
        .collect();
    (Node::<()>::size(text), runs)
}

fn id(font: Font) -> i32 {
    testing::install();
    font.id().0
}

fn title(words: &str) -> Text<'_> {
    Text::new(words).font(Font::title()).shrink_to_fit()
}

#[test]
fn a_text_that_fits_its_font_keeps_it() {
    let (size, runs) = drawn(&mut title("Recents"), 100);
    assert_eq!(size, Size::new(70, 24));
    assert_eq!(
        runs,
        [("Recents".into(), id(Font::title()), FontStyle::Regular)]
    );
}

#[test]
fn a_title_too_wide_steps_down_to_the_interface_face() {
    // 70 px in the title's face, 42 in the interface one.
    let (size, runs) = drawn(&mut title("Recents"), 50);
    assert_eq!(
        size,
        Size::new(42, 17),
        "as tall as the face it is drawn in"
    );
    assert_eq!(
        runs,
        [("Recents".into(), id(Font::ui()), FontStyle::Regular)]
    );
}

#[test]
fn too_wide_for_the_interface_face_it_steps_down_to_the_small_one() {
    // 42 px in the interface face, 35 in the small one.
    let (size, runs) = drawn(&mut title("Recents"), 40);
    assert_eq!(size, Size::new(35, 14));
    assert_eq!(runs[0].1, id(Font::ui_small()));
    let (size, _) = drawn(&mut Text::new("Recents").shrink_to_fit(), 40);
    assert_eq!(size, Size::new(35, 14), "from the interface face, one step");
}

#[test]
fn too_wide_for_the_small_face_it_is_cut_there() {
    // 65 px in the small face; 6 characters and the ellipsis are 35, and
    // stay narrower than 40.
    let small = id(Font::ui_small());
    let (size, runs) = drawn(&mut title("Recently read"), 40);
    assert_eq!(size, Size::new(40, 14));
    assert_eq!(
        runs,
        [
            ("Recent".into(), small, FontStyle::Regular),
            ("…".into(), small, FontStyle::Regular)
        ]
    );
}

#[test]
fn its_style_is_kept_on_every_step() {
    let mut text = Text::new("Recents")
        .font(Font::title())
        .bold()
        .shrink_to_fit();
    let (_, runs) = drawn(&mut text, 40);
    assert_eq!(
        runs,
        [("Recents".into(), id(Font::ui_small()), FontStyle::Bold)]
    );
}

#[test]
fn a_small_text_or_a_reader_text_has_nowhere_to_step() {
    let plain = |font: Font| drawn(&mut Text::new("Recent books").font(font), 40);
    let shrunk = |font: Font| {
        drawn(
            &mut Text::new("Recent books").font(font).shrink_to_fit(),
            40,
        )
    };
    let (small, reader) = (Font::ui_small(), Font::reader());
    assert_eq!(shrunk(small), plain(small));
    assert_eq!(shrunk(reader), plain(reader));
}

#[test]
fn with_a_line_limit_it_steps_down_until_it_fits_in_the_lines() {
    // In the title's face, 10 characters a line: the last of two lines is
    // cut. In the interface face, 16: "the quick brown" and "fox jumps".
    let mut text = title("the quick brown fox jumps").line_limit(2);
    let (size, runs) = drawn(&mut text, 100);
    assert_eq!(size, Size::new(100, 2 * 17));
    let ui = id(Font::ui());
    assert_eq!(
        runs,
        [
            ("the quick brown".into(), ui, FontStyle::Regular),
            ("fox jumps".into(), ui, FontStyle::Regular)
        ]
    );
    // The limit set first, the shrink after: the same.
    let mut text = Text::new("the quick brown fox jumps")
        .font(Font::title())
        .line_limit(2)
        .shrink_to_fit();
    assert_eq!(drawn(&mut text, 100).0, size);
}

#[test]
fn a_text_that_wraps_never_runs_out_of_lines_so_never_shrinks() {
    let mut text = title("the quick brown fox jumps").wrap();
    let (size, runs) = drawn(&mut text, 100);
    assert_eq!(size.height, 3 * 24);
    assert!(runs.iter().all(|run| run.1 == id(Font::title())));
}

/// Measured narrow and then wide, as a stack may: the second width chooses
/// afresh, from the font the text was given.
#[test]
fn each_measure_chooses_from_its_own_font() {
    let mut text = title("Recents");
    drawn(&mut text, 40);
    let (size, runs) = drawn(&mut text, 100);
    assert_eq!(size, Size::new(70, 24));
    assert_eq!(runs[0].1, id(Font::title()));
}

/// The screen tests read the face it is drawn in, not the one it was given.
#[cfg(feature = "inspect")]
#[test]
fn it_reports_the_font_it_is_drawn_in() {
    drawn(&mut title("Recents"), 40);
    let report = testing::descriptions().pop().expect("the text reports");
    assert_eq!(report.prop("font"), Some("small"));
    assert_eq!(report.rect.size, Size::new(35, 14));
}
