//! Which control a touch resolves to when touch areas, grown to a finger's
//! width, overlap their neighbours.

use super::*;
use crate::NATURAL;
use crate::geometry::{Point, Rect, Size};
use crate::layout::{HStack, Modifiers};
use crate::testing::{self, MIN_TOUCH_SIZE};
use crate::view::{Interactions, Node};
use crate::widgets::{Image, Label, Rectangle, TabBar};

const ICON: [u8; 72] = [0; 72];

/// Three controls 20 px wide side by side, each with its touch area grown
/// to 44: every grown area reaches 12 px into its neighbours.
fn narrow_row() -> (Interactions<u8>, [Rect; 3]) {
    testing::install();
    let cell = |message: u8| {
        Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(20).height(20)).on_tap(message)
    };
    let mut row = testing::lower(HStack::new(0).push(cell(0)).push(cell(1)).push(cell(2)));
    Node::<u8>::measure(&mut row, Size::new(60, 20));
    let mut out = Interactions::new(usize::MAX);
    Node::<u8>::interactions(&mut row, Point::new(0, 100), &mut out);
    let own = [0, 20, 40].map(|x| Rect::new(x, 100, 20, 20));
    (out, own)
}

/// A tap inside a control's own bounds goes to that control, at either edge,
/// however far its neighbours' touch areas reach into it.
#[test]
fn a_tap_inside_a_control_goes_to_it_not_to_a_neighbour() {
    let (out, own) = narrow_row();
    assert!(
        out.items()
            .iter()
            .all(|item| item.reach().width() == MIN_TOUCH_SIZE)
    );
    for (index, bounds) in own.iter().enumerate() {
        for x in [bounds.x(), bounds.right() - 1] {
            let point = Point::new(x, 110);
            let message = resolve(&out, point, InputMask::TAP);
            assert_eq!(message, Some(index as u8), "tap at {x}");
        }
    }
}

/// A tap outside every control's own bounds, inside one control's grown
/// touch area alone, still reaches that control: above and below a control
/// shorter than a finger, and beyond the first and last.
#[test]
fn a_tap_in_a_touch_area_alone_reaches_its_control() {
    let (out, _) = narrow_row();
    assert_eq!(resolve(&out, Point::new(0, 90), InputMask::TAP), Some(0));
    assert_eq!(resolve(&out, Point::new(55, 129), InputMask::TAP), Some(2));
    assert_eq!(resolve(&out, Point::new(-12, 110), InputMask::TAP), Some(0));
    assert_eq!(resolve(&out, Point::new(71, 110), InputMask::TAP), Some(2));
}

/// In a tab bar of cells narrower than a finger, a tap 1 px inside either
/// edge of a cell selects that cell.
#[test]
fn a_narrow_tab_takes_every_tap_inside_its_own_bounds() {
    testing::install();
    // 101 less three gaps of 8 is 77: four cells of 19, each tap grown 12 px
    // out each side, past the 8-px gap and into the next cell.
    let tabs = (0..4).map(|_| Label::image(Image::new(&ICON, 24, 24), "T"));
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index));
    Node::<usize>::measure(&mut bar, Size::new(101, 400));
    let mut out = Interactions::new(usize::MAX);
    Node::<usize>::interactions(&mut bar, Point::new(0, 100), &mut out);
    let cells: Vec<(i32, i32)> = out
        .items()
        .iter()
        .map(|item| (item.reach().x(), item.reach().width()))
        .collect();
    assert_eq!(cells, [(-12, 43), (15, 43), (42, 43), (69, 43)]);
    // The second cell's own bounds: 27 to 45.
    let (left, right) = (27, 45);
    for x in [left, right] {
        assert_eq!(
            resolve(&out, Point::new(x, 120), InputMask::TAP),
            Some(1),
            "tap at {x}"
        );
    }
}

/// A control inside a tappable container takes every touch inside what it
/// drew; the container keeps the rest of what it drew, and the control's
/// reach beyond itself still finds it only where the container does not.
#[test]
fn a_control_inside_a_tappable_container_takes_its_own_touches() {
    testing::install();
    let inner = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(20).height(20)).on_tap(1);
    let mut container =
        testing::lower(Modifiers::<u8>::frame(inner, NATURAL.width(60).height(60)).on_tap(0));
    Node::<u8>::measure(&mut container, Size::new(60, 60));
    let mut out = Interactions::new(usize::MAX);
    Node::<u8>::interactions(&mut container, Point::new(100, 100), &mut out);
    // The control is centred: it drew 120 to 140, across and down; its reach
    // is 108 to 152, inside the container's 100 to 160.
    for at in [
        Point::new(120, 120),
        Point::new(139, 139),
        Point::new(130, 130),
    ] {
        assert_eq!(resolve(&out, at, InputMask::TAP), Some(1), "{at:?}");
    }
    for at in [
        Point::new(110, 130),
        Point::new(100, 100),
        Point::new(159, 159),
    ] {
        assert_eq!(resolve(&out, at, InputMask::TAP), Some(0), "{at:?}");
    }
}

/// Previous and Next walk a row from each of three controls side by side;
/// with nothing focused they walk nothing.
#[test]
fn controls_side_by_side_walk_a_row() {
    let (out, _) = narrow_row();
    for focus in 0..3 {
        assert!(walks_a_row(&out, focus), "from {focus}");
    }
    assert!(!walks_a_row(&out, usize::MAX));
}

/// Beside means level and apart: not the row under, and not a control drawn
/// inside the row, which is level with it but no step along it.
#[test]
fn beside_is_level_and_apart() {
    let row = Rect::new(0, 0, 100, 20);
    assert!(
        beside(row, Rect::new(100, 0, 40, 20)),
        "the control after it"
    );
    assert!(beside(Rect::new(100, 0, 40, 20), row), "and before it");
    assert!(!beside(row, Rect::new(0, 20, 100, 20)), "the row under it");
    assert!(
        !beside(row, Rect::new(80, 2, 16, 16)),
        "a control inside it"
    );
}
