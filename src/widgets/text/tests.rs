//! What `Text` measures and draws.

use super::{Text, TextAlignment};
use crate::geometry::{Point, Size};
use crate::host::Font;
use crate::testing;
use crate::view::Node;

#[test]
fn text_in_a_missing_face_never_reaches_the_host() {
    testing::install();
    testing::reset();
    let mut text = Text::new("invisible").font(Font::UNAVAILABLE);
    Node::<()>::measure(&mut text, Size::new(200, 100));
    Node::<()>::render(&text, Point::ORIGIN);

    assert_eq!(Node::<()>::size(&text), Size::ZERO);
    assert_eq!(
        testing::unavailable_text_draws(),
        0,
        "the fake drops a draw in font 0, so only this count shows it was asked"
    );
}

#[test]
fn a_title_is_its_own_face_and_larger_than_the_interface() {
    testing::install();
    testing::reset();
    let mut ui = Text::new("42");
    let mut title = Text::new("42").font(Font::title());
    Node::<()>::measure(&mut ui, Size::new(200, 100));
    Node::<()>::measure(&mut title, Size::new(200, 100));
    assert_ne!(
        Font::title().id(),
        Font::ui().id(),
        "the host gave it its own face"
    );
    assert!(Node::<()>::size(&title).height > Node::<()>::size(&ui).height);
}

fn texts(text: &mut Text, available: Size) -> Vec<(Point, String)> {
    testing::install();
    testing::reset();
    Node::<()>::measure(text, available);
    Node::<()>::render(text, Point::new(10, 20));
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            crate::testing::DrawOp::Text { origin, text, .. } => Some((origin, text)),
            _ => None,
        })
        .collect()
}

#[test]
fn one_line_is_cut_with_an_ellipsis_to_the_width_offered() {
    // 6 px a character: 60 px holds 10, and the characters and the
    // ellipsis stay narrower than it, so 8 and the ellipsis.
    let mut text = Text::new("Middlemarch, a study");
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(Node::<()>::size(&text), Size::new(60, 17));
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "Middlema".into()),
            (Point::new(58, 20), "…".into())
        ]
    );
}

#[test]
fn text_that_fits_is_its_natural_width_and_drawn_whole() {
    let mut text = Text::new("Hello");
    let drawn = texts(&mut text, Size::new(300, 100));
    assert_eq!(Node::<()>::size(&text), Size::new(30, 17));
    assert_eq!(drawn, [(Point::new(10, 20), "Hello".into())]);
}

#[test]
fn a_line_limit_wraps_on_words_and_cuts_the_last_line() {
    let mut text = Text::new("the quick brown fox jumps over").line_limit(2);
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(Node::<()>::size(&text), Size::new(60, 34), "two lines");
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "the quick".into()),
            (Point::new(10, 37), "brown fo".into()),
            (Point::new(58, 37), "…".into()),
        ]
    );
}

#[test]
fn wrap_takes_as_many_lines_as_it_needs() {
    let mut text = Text::new("the quick brown fox jumps over").wrap();
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(Node::<()>::size(&text).height, 3 * 17);
    let lines: Vec<_> = drawn.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(lines, ["the quick", "brown fox", "jumps over"]);
}

#[test]
fn wrapped_lines_are_placed_by_the_alignment() {
    let mut text = Text::new("ab cdef")
        .wrap()
        .multiline_alignment(TextAlignment::Center);
    let drawn = texts(&mut text, Size::new(30, 100));
    // "ab" is 12 wide in 30: 9 in; "cdef" is 24: 3 in.
    assert_eq!(
        drawn,
        [
            (Point::new(19, 20), "ab".into()),
            (Point::new(13, 37), "cdef".into())
        ]
    );
    let mut text = Text::new("ab cdef")
        .wrap()
        .multiline_alignment(TextAlignment::Trailing);
    let drawn = texts(&mut text, Size::new(30, 100));
    assert_eq!(drawn[0].0, Point::new(28, 20));
}

#[test]
fn a_hard_newline_cuts_a_single_line_text() {
    let mut text = Text::new("first\nsecond");
    let drawn = texts(&mut text, Size::new(300, 100));
    let lines: Vec<_> = drawn.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(lines, ["first", "…"], "more follows, so it says so");
}

#[test]
fn foreground_ink_reaches_the_host() {
    let mut text = Text::new("Go").foreground(crate::host::Ink::White);
    testing::install();
    testing::reset();
    Node::<()>::measure(&mut text, Size::new(300, 100));
    Node::<()>::render(&text, Point::ORIGIN);
    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert!(lines[0].ends_with("white"), "{lines:?}");
}

/// Wrapping walks the string each time; it never collects lines. The draw
/// itself is out of scope: the recording double allocates to record.
#[test]
fn wrapping_allocates_nothing() {
    use crate::testing::allocations::allocations;
    testing::install();
    let mut text = Text::new("the quick brown fox jumps over the lazy dog").line_limit(3);
    let counted = allocations(|| {
        Node::<()>::measure(&mut text, Size::new(60, 100));
        let mut lines = 0;
        super::lines::for_each_line(&text.look, &text.content, 60, &mut |_, _| lines += 1);
        assert_eq!(lines, 3);
    });
    assert_eq!(counted, 0);
}

#[test]
fn a_cut_wrapped_text_offered_no_width_is_its_lines_wide() {
    testing::install();
    let mut text = Text::new("Line one\nLine two\nLine three").line_limit(2);
    Node::<()>::measure(&mut text, Size::new(crate::layout::INFINITY, 100));
    // "Line two" and its ellipsis: 8 characters and one, 6 px each.
    assert_eq!(Node::<()>::size(&text), Size::new(9 * 6, 2 * 17));
}

/// A borrowed text draws what an owned one does, wrapped or cut, and
/// building, measuring and drawing it copies none of the app's words.
#[test]
fn a_borrowed_text_draws_the_same_and_copies_nothing() {
    use crate::testing::allocations::allocations;
    testing::install();
    let words = String::from("the quick brown fox jumps over the lazy dog");
    let drawn = |view: &mut dyn Node<()>| {
        testing::reset();
        view.measure(Size::new(60, 100));
        view.render(Point::new(4, 8));
        let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
        (view.size(), lines)
    };
    let mut owned = Text::new(words.clone()).line_limit(2).bold();
    let mut borrowed = Text::new(words.as_str()).line_limit(2).bold();
    assert_eq!(drawn(&mut borrowed), drawn(&mut owned));

    let built = allocations(|| {
        let mut text = Text::new(words.as_str()).font(Font::ui_small());
        Node::<()>::measure(&mut text, Size::new(60, 100));
    });
    assert_eq!(built, 0, "no copy of the words");
}

/// A text's look wastes no byte on padding: the font's id and its style are
/// kept apart, so the style packs with the other one-byte fields. Every text
/// a list holds is that much smaller.
#[test]
fn a_look_packs_its_small_fields() {
    use super::Look;
    use crate::host::FontId;
    let words = size_of::<Size>() + size_of::<Option<&'static super::lines::Lines>>();
    // The id, then the style, the ink, the line count and the alignment.
    assert_eq!(size_of::<Look>(), words + size_of::<FontId>() + 4);
}

// The reader's cut: as many characters as stay narrower than the width with
// the "…", whatever they end in.

/// The words drawn, without where.
fn words(text: &mut Text, available: Size) -> Vec<String> {
    texts(text, available)
        .into_iter()
        .map(|(_, words)| words)
        .collect()
}

const BOOK: &str = "Book 1: The Longest Title The Longest Title Ever Written";

#[test]
fn a_book_title_is_cut_between_characters_at_any_width() {
    // 180 px: 28 characters and the ellipsis are 174, narrower; 29 are not.
    let drawn = texts(&mut Text::new(BOOK), Size::new(180, 100));
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "Book 1: The Longest Title Th".into()),
            (Point::new(10 + 28 * 6, 20), "…".into())
        ]
    );
    let wider = words(&mut Text::new(BOOK), Size::new(43 * 6, 100));
    assert_eq!(wider, ["Book 1: The Longest Title The Longest Tit", "…"]);
}

#[test]
fn a_space_before_the_ellipsis_is_kept() {
    // 45 px: "hello " and the ellipsis are 42.
    let drawn = texts(&mut Text::new("hello world"), Size::new(45, 100));
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "hello ".into()),
            (Point::new(10 + 6 * 6, 20), "…".into())
        ]
    );
}

#[test]
fn a_text_as_wide_as_its_line_is_drawn_whole_and_one_px_narrower_cut() {
    assert_eq!(
        words(&mut Text::new("Hello"), Size::new(30, 100)),
        ["Hello"]
    );
    // 29 px: three characters and the ellipsis are 24; four are 30.
    assert_eq!(
        words(&mut Text::new("Hello"), Size::new(29, 100)),
        ["Hel", "…"]
    );
}

#[test]
fn a_single_long_word_is_cut_between_characters() {
    let mut text = Text::new("Supercalifragilistic");
    assert_eq!(words(&mut text, Size::new(60, 100)), ["Supercal", "…"]);
}

#[test]
fn with_no_room_for_a_character_the_ellipsis_is_drawn_alone() {
    assert_eq!(words(&mut Text::new("Hello"), Size::new(5, 100)), ["…"]);
}

#[test]
fn the_last_line_of_a_wrapped_text_is_all_the_rest_cut_between_characters() {
    // 12 characters a line: "the quick", then the rest, 10 characters of it
    // and the ellipsis, the space after "fox" kept.
    let mut text = Text::new("the quick brown fox jumps over").line_limit(2);
    assert_eq!(
        words(&mut text, Size::new(72, 100)),
        ["the quick", "brown fox ", "…"]
    );
}
