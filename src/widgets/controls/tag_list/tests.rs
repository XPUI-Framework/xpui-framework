//! Where tags go, how they look, and what they take: nothing when shown
//! only, focus and taps when they act.

use alloc::string::String;
use alloc::vec::Vec;

use super::{GAP, PAD, SIDE, TagList, font};
use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Shape};
use crate::layout::SelectionStyle;
use crate::testing::{self, DrawOp};
use crate::view::engine::Seal;
use crate::view::{InputMask, Interactions, Node, View};

/// The tags laid out `width` wide at `origin`: their size, their plaques in
/// order (their 1-pixel outlines), the text drawn, and what they declare.
fn laid_out<I>(tags: I, width: i32, origin: Point) -> (Size, Vec<Rect>, Vec<String>, usize)
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
{
    testing::install();
    testing::reset();
    let mut view = View::<u8>::lower(TagList::new(tags), Seal);
    view.measure(Size::new(width, 400));
    let mut out = Interactions::new(0);
    view.interactions(origin, &mut out);
    view.render(origin);
    let (mut plaques, mut texts) = (Vec::new(), Vec::new());
    for op in testing::ops_log() {
        match op {
            DrawOp::Shape {
                rect,
                shape: Shape::Capsule,
                stroke: Some(1),
                ink: Ink::Black,
            } => plaques.push(rect),
            DrawOp::Text { text, .. } => texts.push(text),
            _ => {}
        }
    }
    (view.size(), plaques, texts, out.len())
}

fn plaque_width(tag: &str) -> i32 {
    font().text_width(tag) + 2 * SIDE
}

/// Tags go left to right, and the one that would cross the edge starts the
/// next line, whole.
#[test]
fn tags_wrap_whole_onto_the_next_line() {
    let tags = ["Science Fiction", "Classics", "Space Opera"];
    let first_two = plaque_width(tags[0]) + GAP + plaque_width(tags[1]);
    // Room for the first two and not the third.
    let width = first_two + GAP + plaque_width(tags[2]) - 1;
    let (size, plaques, texts, _) = laid_out(tags, width, Point::new(10, 20));
    let height = font().line_height() + 2 * PAD;
    assert_eq!(
        plaques,
        [
            Rect::new(10, 20, plaque_width(tags[0]), height),
            Rect::new(
                10 + plaque_width(tags[0]) + GAP,
                20,
                plaque_width(tags[1]),
                height
            ),
            Rect::new(10, 20 + height + GAP, plaque_width(tags[2]), height),
        ]
    );
    assert_eq!(texts, tags);
    assert_eq!(size, Size::new(first_two, 2 * height + GAP));
}

/// A tag wider than the line takes the whole line and ends in an ellipsis,
/// and the next one starts below it.
#[test]
fn a_tag_wider_than_the_line_is_cut_short() {
    let long = "A category name far too long for any line of this list";
    let width = plaque_width(long) / 2;
    let (size, plaques, texts, _) = laid_out([long, "Short"], width, Point::ORIGIN);
    assert_eq!(plaques[0].width(), width, "the whole line, no more");
    assert_eq!(plaques[1].x(), 0, "the next tag starts a line of its own");
    assert!(plaques[1].y() > plaques[0].bottom());
    assert_eq!(texts.last().map(String::as_str), Some("Short"));
    assert!(texts.iter().any(|text| text == "…"), "{texts:?}");
    assert!(texts.iter().all(|text| text.as_str() != long), "{texts:?}");
    assert_eq!(size.width, width);
}

/// No tags: no size, nothing drawn, so a screen leaves no gap for them.
#[test]
fn no_tags_draw_nothing_and_take_no_room() {
    let (size, plaques, texts, _) = laid_out(core::iter::empty::<&str>(), 300, Point::ORIGIN);
    assert_eq!(size, Size::ZERO);
    assert!(plaques.is_empty() && texts.is_empty());
}

/// Tags are for showing: no focus stop and no tap.
#[test]
fn tags_take_no_input() {
    let (_, plaques, _, declared) = laid_out(["Fiction", "Mystery"], 300, Point::ORIGIN);
    assert_eq!(plaques.len(), 2);
    assert_eq!(declared, 0);
}

/// The parts of a string split apart are tags as a slice's strings are:
/// nothing copied.
#[test]
fn a_split_string_is_a_list_of_tags() {
    let kept = "Science Fiction\nClassics";
    let from_slice = laid_out(["Science Fiction", "Classics"], 300, Point::ORIGIN);
    let from_split = laid_out(kept.split('\n'), 300, Point::ORIGIN);
    assert_eq!(from_slice, from_split);
}

/// Each tag reports its words, and whether it was cut.
#[cfg(feature = "inspect")]
#[test]
fn each_tag_reports_its_words_and_whether_it_was_cut() {
    let long = "A category name far too long for any line of this list";
    laid_out(["Classics", long], plaque_width(long) / 2, Point::ORIGIN);
    let tags: Vec<_> = testing::descriptions()
        .into_iter()
        .filter(|report| report.kind == "tag")
        .map(|report| (report.label.clone(), report.prop("cut").map(String::from)))
        .collect();
    assert_eq!(
        tags,
        [
            (String::from("Classics"), Some(String::from("no"))),
            (String::from(long), Some(String::from("yes"))),
        ]
    );
}

/// Tags with an action: the outlines drawn, the rects declared and the
/// messages they send, and the strokes 3 px wide (a ring), with the tag at
/// `focus` among those that act holding focus, on a board with a
/// touchscreen when `touch`.
fn acting(focus: usize, touch: bool) -> (Vec<Rect>, Vec<(Rect, Option<usize>)>, Vec<Rect>) {
    let (plaques, declared, rings, _) = acting_in(None, focus, touch);
    (plaques, declared, rings)
}

/// What [`acting_in`] saw: [`acting`]'s three, and the light-grey fills
/// drawn.
type Acted = (Vec<Rect>, Vec<(Rect, Option<usize>)>, Vec<Rect>, Vec<Rect>);

/// As [`acting`], in `style` when the theme answers one, and the
/// light-grey fills drawn too.
pub(super) fn acting_in(style: Option<SelectionStyle>, focus: usize, touch: bool) -> Acted {
    testing::install();
    testing::reset();
    if let Some(style) = style {
        crate::layout::set_theme_style(style);
    }
    testing::set_has_touchscreen(touch);
    let linked = [true, false, true];
    let tags = TagList::new(["Science Fiction", "Classics", "Space Opera"])
        .on_tag_tap(|index| linked[index].then_some(index));
    let mut view = View::<usize>::lower(tags, Seal);
    view.measure(Size::new(400, 400));
    let mut out = Interactions::new(focus);
    view.interactions(Point::ORIGIN, &mut out);
    view.render(Point::ORIGIN);
    let declared = out
        .items()
        .iter()
        .map(|item| {
            assert_eq!(item.mask, InputMask::DEFAULT);
            assert!(item.mask.contains(InputMask::GROWN), "a finger's reach");
            (item.rect, item.trigger.resolve(item.rect, 0))
        })
        .collect();
    let (mut plaques, mut rings, mut fills) = (Vec::new(), Vec::new(), Vec::new());
    for op in testing::ops_log() {
        match op {
            DrawOp::Shape {
                rect,
                stroke: Some(1),
                ..
            } => plaques.push(rect),
            DrawOp::Shape {
                rect,
                stroke: Some(3),
                ..
            } => rings.push(rect),
            DrawOp::Shape {
                rect,
                stroke: None,
                ink: Ink::LightGrey,
                ..
            } => fills.push(rect),
            _ => {}
        }
    }
    (plaques, declared, rings, fills)
}

/// A tag with a message is a control and one with none is not: focus and
/// taps go to the first and third, in order, and pass the second by.
#[test]
fn only_the_tags_with_a_message_act() {
    let (outlines, declared, _) = acting(9, false);
    assert_eq!(
        declared,
        [(outlines[0], Some(0)), (outlines[1], Some(2))],
        "on a board without a touchscreen, what each drew"
    );
}

/// A tag with nothing to open is its words alone: only the two that act
/// are outlined.
#[test]
fn only_the_tags_that_act_are_outlined() {
    let (outlines, declared, _) = acting(9, false);
    let acting: Vec<_> = declared.iter().map(|(rect, _)| *rect).collect();
    assert_eq!(outlines, acting);
}

/// Under the ring, the focused tag is ringed 7 px out, 2 px short of the tag
/// beside it; the others are not.
#[test]
fn the_focused_tag_is_ringed_clear_of_its_neighbour() {
    let ring_option = Some(SelectionStyle::ring());
    let (outlines, _, rings, _) = acting_in(ring_option, 1, false);
    let ring = Rect::new(
        outlines[1].x() - 7,
        outlines[1].y() - 7,
        outlines[1].width() + 14,
        outlines[1].height() + 14,
    );
    assert_eq!(rings, [ring], "round the second that acts: the third tag");
    let (_, _, none, _) = acting_in(ring_option, 9, false);
    assert!(none.is_empty());
    // The second tag, unoutlined, sits where a shown list puts it.
    let tags = ["Science Fiction", "Classics", "Space Opera"];
    let (_, shown, _, _) = laid_out(tags, 400, Point::ORIGIN);
    assert_eq!(shown[1].right() + GAP, outlines[1].x());
    assert_eq!(ring.x(), shown[1].right() + 2);
}

/// A tag declares what it drew on a board with a touchscreen too, and the
/// look is the same: the runtime grows it to a finger's reach.
#[cfg(feature = "touch")]
#[test]
fn a_tag_declares_what_it_drew_on_a_touchscreen() {
    let (keys, _, _) = acting(9, false);
    let (plaques, declared, _) = acting(9, true);
    assert_eq!(plaques, keys);
    assert_eq!(declared, [(plaques[0], Some(0)), (plaques[1], Some(2))]);
}

/// A tag that acts reports whether it holds focus.
#[cfg(feature = "inspect")]
#[test]
fn a_tag_that_acts_reports_its_focus() {
    acting(0, false);
    let focused: Vec<_> = testing::descriptions()
        .into_iter()
        .filter(|report| report.kind == "tag")
        .map(|report| report.prop("focused").map(String::from))
        .collect();
    let [yes, no] = [Some(String::from("yes")), Some(String::from("no"))];
    assert_eq!(focused, [yes, no.clone(), no]);
}

/// The capsules drawn solid and those outlined, in order, for three tags
/// with `selected` set, where only the tags `acts` names have a message.
fn looks(selected: u64, acts: fn(usize) -> bool) -> (Vec<Rect>, Vec<Rect>) {
    testing::install();
    testing::reset();
    let tags = TagList::new(["Science Fiction", "Classics", "Space Opera"])
        .on_tag_tap(move |index| acts(index).then_some(index))
        .selected(selected);
    let mut view = View::<usize>::lower(tags, Seal);
    view.measure(Size::new(400, 400));
    view.interactions(Point::ORIGIN, &mut Interactions::new(9));
    view.render(Point::ORIGIN);
    let (mut solid, mut outlined) = (Vec::new(), Vec::new());
    for op in testing::ops_log() {
        match op {
            DrawOp::Shape {
                rect,
                stroke: None,
                ink: Ink::Black,
                ..
            } => solid.push(rect),
            DrawOp::Shape {
                rect,
                stroke: Some(1),
                ..
            } => outlined.push(rect),
            _ => {}
        }
    }
    (solid, outlined)
}

/// The tags whose bits are set are on, solid black with white words; the
/// rest are outlined.
#[test]
fn the_selected_tags_are_solid() {
    let (solid, outlined) = looks(0b101, |_| true);
    assert_eq!((solid.len(), outlined.len()), (2, 1));
    assert!(solid[0].right() < outlined[0].x() && outlined[0].right() < solid[1].x());
}

/// A tag set on is solid whether it acts or not; one off that does not act
/// keeps its words alone, and only the one off that acts is outlined.
#[test]
fn a_selected_tag_is_solid_even_when_it_does_not_act() {
    let (solid, outlined) = looks(0b010, |index| index == 2);
    assert_eq!((solid.len(), outlined.len()), (1, 1));
    assert!(solid[0].right() < outlined[0].x());
}

mod highlight;
