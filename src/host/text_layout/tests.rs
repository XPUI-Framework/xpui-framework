//! Fitting and wrapping against the fake's fixed advance: 6 px a character
//! in the interface face.

use super::{ELLIPSIS, fit, next_char, next_line};
use crate::host::Font;
use crate::testing;

fn ui() -> Font {
    testing::install();
    Font::ui()
}

#[test]
fn the_longest_prefix_that_fits() {
    let font = ui();
    assert_eq!(fit("abcdef", font, 36), (6, 36), "all of it");
    assert_eq!(fit("abcdef", font, 35), (5, 30));
    assert_eq!(fit("abcdef", font, 5), (0, 0));
}

#[test]
fn a_prefix_never_splits_a_character() {
    let font = ui();
    let (end, _) = fit("ééé", font, 13);
    assert!("ééé".is_char_boundary(end));
    assert_eq!(end, "éé".len());
}

#[test]
fn lines_break_at_the_last_space_that_fits() {
    let font = ui();
    // 10 characters a line.
    let text = "the quick brown fox";
    assert_eq!(next_line(text, font, 60), (9, 10), "\"the quick\"");
    assert_eq!(next_line(&text[10..], font, 60), (9, 9), "\"brown fox\"");
}

#[test]
fn a_newline_always_breaks() {
    let font = ui();
    assert_eq!(next_line("ab\ncd", font, 600), (2, 3));
}

#[test]
fn a_word_wider_than_the_line_is_broken_where_it_stops_fitting() {
    let font = ui();
    assert_eq!(next_line("abcdefghijkl", font, 30), (5, 5));
    assert_eq!(next_line("abc", font, 2), (1, 1), "always one character");
}

#[test]
fn the_ellipsis_is_one_character() {
    assert_eq!(ELLIPSIS.chars().count(), 1);
}

#[test]
fn the_next_character_is_as_long_as_its_encoding() {
    let text = "aé€😀";
    let mut at = 0;
    for expected in ['a', 'é', '€', '😀'] {
        assert_eq!(next_char(text, at), expected.len_utf8(), "at {at}");
        at += expected.len_utf8();
    }
    assert_eq!(next_char(text, at), 0, "nothing past the end");
}
