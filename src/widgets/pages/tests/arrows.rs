//! The page arrows: where they stand, what they draw, what they declare and
//! how they report themselves.

use super::drawn;
use crate::geometry::{Point, Rect, Size};
use crate::view::{InputMask, Interactions};
use crate::widgets::{PagedView, Paging, Text};

/// Ten rows 3 apart in 300 × 100, on `page`: the arrows and the lines drawn.
fn arrows_on(page: usize) -> (Vec<(Rect, Option<i32>)>, Vec<String>) {
    let paging = Paging::new();
    let rows = || (0..10).map(|number| Text::new(crate::join!("Row ", number)));
    drawn::<i32>(
        &mut PagedView::new(paging.clone(), 3, rows()).turns(1, 2),
        Size::new(300, 100),
    );
    for _ in 0..page {
        paging.next();
    }
    let mut view = PagedView::new(paging, 3, rows()).turns(1, 2);
    let lines = drawn::<i32>(&mut view, Size::new(300, 100));
    let mut out = Interactions::new(usize::MAX);
    crate::view::Node::interactions(&mut view, Point::new(0, 100), &mut out);
    let taps = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::TAP));
    let taps = taps.map(|item| (item.rect, item.trigger.resolve(item.rect, 0)));
    (taps.collect(), lines)
}

#[test]
fn the_arrows_stand_at_either_end_of_the_bottom_the_way_on_first() {
    let (taps, lines) = arrows_on(0);
    let (back, on) = (Rect::new(0, 160, 57, 40), Rect::new(243, 160, 57, 40));
    assert_eq!(taps, [(on, Some(2)), (back, Some(1))], "the way on first");
    let drawn: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|line| !line.starts_with("text"))
        .collect();
    assert_eq!(
        drawn,
        [
            "clip        (20,171 17x17)",
            "line        (23,179) -> (34,179) width=3",
            "line        (23,179) -> (29,173) width=3",
            "line        (23,179) -> (29,185) width=3",
            "clip        none",
            "shape       (243,160 57x40) capsule stroke=2",
            "clip        (263,171 17x17)",
            "line        (276,179) -> (265,179) width=3",
            "line        (276,179) -> (270,173) width=3",
            "line        (276,179) -> (270,185) width=3",
            "clip        none",
        ],
        "the way back plain on the first page, each arrow clipped to its square"
    );
    let (_, last) = arrows_on(3);
    let capsules: Vec<&String> = last
        .iter()
        .filter(|line| line.contains("capsule"))
        .collect();
    assert_eq!(capsules, ["shape       (0,160 57x40) capsule stroke=2"]);
}

#[cfg(feature = "inspect")]
#[test]
fn the_arrows_report_as_buttons_in_their_style() {
    for (page, styles) in [
        (0, ["plain", "bordered"]),
        (1, ["bordered"; 2]),
        (3, ["bordered", "plain"]),
    ] {
        arrows_on(page);
        let buttons: Vec<(i32, String, Option<String>)> = crate::testing::descriptions()
            .into_iter()
            .filter(|report| report.kind == "button")
            .map(|report| {
                let style = report.prop("style").map(str::to_owned);
                (report.rect.x(), report.label, style)
            })
            .collect();
        let expected = [(0, styles[0]), (243, styles[1])]
            .map(|(x, style)| (x, String::new(), Some(style.to_owned())));
        assert_eq!(buttons, expected, "page {page}");
    }
}
