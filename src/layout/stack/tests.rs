use super::*;
use crate::widgets::Text;

/// A stack told how many children it holds keeps a slot for each and no
/// more: two children take two, not the four a growing vector rounds to.
#[test]
fn a_stack_with_room_holds_exactly_its_children() {
    crate::testing::install();
    let column = VStack::<()>::with_room(0, 2)
        .push(Text::new("a"))
        .push(Text::new("b"));
    assert_eq!(column.0.children.capacity(), 2);
    let row = HStack::<()>::with_room(0, 1).push(Text::new("a"));
    assert_eq!(row.0.children.capacity(), 1);
}

/// A stack boxes the view an `Either` or an `Option` chose, never the
/// choice: a box as big as the chosen branch, not as the larger one.
#[test]
fn a_stack_boxes_the_branch_a_choice_chose() {
    use crate::layout::Spacer;
    use crate::view::Either;
    use core::mem::{size_of, size_of_val};
    crate::testing::install();
    let column = VStack::<()>::with_room(0, 2)
        .push(Either::<Spacer, Text>::First(Spacer::new()))
        .push(Some(Spacer::new()));
    for child in &column.0.children {
        assert_eq!(size_of_val(&**child), size_of::<Spacer>());
    }
}

/// A pushed `None` adds no child and allocates nothing; a pushed `Some`
/// allocates one box, the size of its view's node, as pushing the view
/// itself does.
#[test]
fn a_pushed_option_costs_what_its_view_does() {
    use crate::testing::allocations::allocations;
    use crate::view::engine::Seal;
    use core::mem::size_of_val;
    crate::testing::install();
    let node = size_of_val(&View::<()>::lower(Text::new("a"), Seal));

    let column = VStack::<()>::with_room(0, 1);
    let mut pushed = None;
    let made = allocations(|| pushed = Some(column.push(None::<Text>)));
    assert_eq!(made, 0, "an absent view takes no heap");
    assert!(pushed.expect("pushed").0.children.is_empty());

    let column = VStack::<()>::with_room(0, 1);
    let text = Some(Text::new("a"));
    let mut pushed = None;
    let made = allocations(|| pushed = Some(column.push(text)));
    assert_eq!(made, 1, "one box, the text's");
    let column = pushed.expect("pushed");
    assert_eq!(column.0.children.len(), 1);
    assert_eq!(size_of_val(&*column.0.children[0]), node);

    let column = VStack::<()>::with_room(0, 1);
    let text = Text::new("a");
    let mut pushed = None;
    let made = allocations(|| pushed = Some(column.push(text)));
    assert_eq!(made, 1, "the bare view: the same one box");
}
