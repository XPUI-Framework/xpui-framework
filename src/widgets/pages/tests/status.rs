//! The status line: its words, and how it draws them.

use super::drawn;
use crate::geometry::Size;
use crate::view::engine::Seal;
use crate::view::{Node, View};
use crate::widgets::StatusText;

#[test]
fn the_status_line_says_only_what_it_was_given() {
    use crate::widgets::ClockFormat::{TwelveHour, TwentyFourHour};
    assert_eq!(StatusText::new().clock(0, 5, TwelveHour).text(), "12:05 AM");
    assert_eq!(
        StatusText::new()
            .clock(12, 0, TwelveHour)
            .battery(140)
            .text(),
        "12:00 PM  100%"
    );
    assert_eq!(
        StatusText::new().clock(0, 5, TwentyFourHour).text(),
        "00:05"
    );
    assert_eq!(
        StatusText::new().clock(21, 41, TwentyFourHour).text(),
        "21:41"
    );
    assert_eq!(StatusText::new().battery(7).text(), "7%");
    assert_eq!(StatusText::new().text(), "");
}

#[test]
fn the_status_line_draws_its_one_line_and_nothing_when_empty() {
    let lines = drawn::<()>(
        &mut View::lower(StatusText::new().battery(87), Seal),
        Size::new(300, 100),
    );
    assert_eq!(lines, ["text        (0,100) \"87%\" font=1003 regular"]);
    let mut empty = View::<()>::lower(StatusText::new(), Seal);
    assert!(drawn::<()>(&mut empty, Size::new(300, 100)).is_empty());
    assert_eq!(Node::<()>::size(&empty), Size::ZERO);
}
