//! Stacks: lay children out along one axis.
//!
//! The axis and cross-alignment live in [`axis`]; this is the layout itself.
//!
//! [`VStack`] and [`HStack`] are the same algorithm with the axes swapped, so
//! they share one implementation. Both do a two-pass layout: fixed-size
//! children are measured first, then whatever space is left is split between
//! the flexible ones. Without that split, a [`Spacer`](super::Spacer) would be
//! measured against the full screen and push its siblings off the bottom.

use alloc::boxed::Box;
use alloc::vec::Vec;

pub(crate) mod across;
mod axis;

pub use axis::Alignment;
use axis::Axis;

use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};

struct Stack<'a, M> {
    children: Vec<Box<dyn Node<M> + 'a>>,
    spacing: i32,
    axis: Axis,
    alignment: Alignment,
    measured: Size,
}

impl<M> Stack<'_, M> {
    // Out of line: a stack is built at many places, each a call.
    #[inline(never)]
    fn new(axis: Axis, spacing: i32) -> Self {
        Stack {
            children: Vec::new(),
            spacing,
            axis,
            alignment: Alignment::Start,
            measured: Size::ZERO,
        }
    }

    /// Room for exactly `count` children from the start, so a stack whose
    /// children are known holds no slot it never fills.
    fn with_room(axis: Axis, spacing: i32, count: usize) -> Self {
        let mut stack = Self::new(axis, spacing);
        stack.children.reserve_exact(count);
        stack
    }

    fn total_spacing(&self) -> i32 {
        self.spacing * (self.children.len().saturating_sub(1)) as i32
    }

    fn measure(&mut self, available: Size) {
        self.measure_children(available);
        across::leave();
    }

    fn measure_children(&mut self, available: Size) {
        let axis = self.axis;
        let available_main = axis.main(available);
        let available_cross = axis.cross(available);

        // Pass 1: fixed children take what they need.
        let mut fixed_main: i32 = 0;
        let mut flexible = 0;
        for child in &mut self.children {
            if child.stacking().flexible {
                flexible += 1;
            } else {
                across::enter(axis == Axis::Horizontal);
                child.measure(axis.size(available_main, available_cross));
                // Saturating: a child offered an unbounded height may report
                // one, and three of those must not wrap into a negative.
                fixed_main = fixed_main.saturating_add(axis.main(child.size()));
            }
        }

        self.share(available, fixed_main, flexible);
    }

    /// Pass 2: the `flexible` children divide what the fixed ones, `fixed`
    /// pixels along the stack, leave of `available`; then the stack's size.
    fn share(&mut self, available: Size, fixed_main: i32, flexible: i32) {
        let axis = self.axis;
        let available_cross = axis.cross(available);
        let spacing = self.total_spacing();
        let leftover = (axis.main(available) - fixed_main - spacing).max(0);
        let share = leftover / flexible.max(1);
        // One walk, asking each child once: a flexible one is measured, then
        // every one is counted.
        let (mut main, mut cross) = (0, 0);
        for child in &mut self.children {
            let stacking = child.stacking();
            if stacking.flexible {
                across::enter(axis == Axis::Horizontal);
                child.measure(axis.size(share, available_cross));
            }
            let size = child.size();
            main += axis.main(size);
            // Spacers are excluded: they record the full cross extent they
            // were offered, so counting them would size the stack to the
            // space available rather than to its content.
            if stacking.counts_across {
                cross = cross.max(axis.cross(size));
            }
        }

        self.measured = axis.size(main + spacing, cross);
    }

    /// [`keep_room`](VStack::keep_room): measured as usual, then, when the
    /// fixed children leave a flexible one less than `least`, measured again
    /// in order, each against as much less as is missing until they have
    /// given it back, and the flexible ones share again. A square board
    /// gives way; a line of text cannot.
    fn keep_room(&mut self, available: Size, least: i32) {
        self.keep_room_children(available, least);
        across::leave();
    }

    fn keep_room_children(&mut self, available: Size, least: i32) {
        self.measure_children(available);
        let axis = self.axis;
        let (mut fixed, mut flexible) = (0, 0);
        for child in &self.children {
            match child.stacking().flexible {
                true => flexible += 1,
                false => fixed += axis.main(child.size()),
            }
        }
        let mut over = fixed + self.total_spacing() + least * flexible - axis.main(available);
        if over <= 0 {
            return;
        }
        for child in self
            .children
            .iter_mut()
            .filter(|child| !child.stacking().flexible)
        {
            if over <= 0 {
                break;
            }
            let own = axis.main(child.size());
            across::enter(axis == Axis::Horizontal);
            child.measure(axis.size(own - over, axis.cross(available)));
            let given = own - axis.main(child.size());
            (over, fixed) = (over - given, fixed - given);
        }
        self.share(available, fixed, flexible);
    }

    /// The child origin `render` and `interactions` both use, so the one place
    /// that derives a position is shared rather than written twice.
    fn place(&self, cursor: Point, child: &dyn Node<M>) -> Point {
        Stack::place_at(cursor, child, self.axis, self.alignment, self.measured)
    }

    /// `place` without borrowing the whole stack, so the `&mut` interaction
    /// walk can use the very same arithmetic.
    fn place_at(
        cursor: Point,
        child: &dyn Node<M>,
        axis: Axis,
        alignment: Alignment,
        measured: Size,
    ) -> Point {
        let slack = axis.cross(measured) - axis.cross(child.size());
        let offset = match alignment {
            Alignment::Start => 0,
            Alignment::Center => slack / 2,
            Alignment::End => slack,
        }
        .max(0);
        axis.advance_cross(cursor, offset)
    }

    fn render(&self, origin: Point) {
        let mut cursor = origin;
        for child in &self.children {
            crate::layout::end_outline();
            child.render(self.place(cursor, child.as_ref()));
            cursor = self
                .axis
                .advance(cursor, self.axis.main(child.size()) + self.spacing);
        }
    }

    /// Walks children in the same order and with the same cursor arithmetic as
    /// `render`, via the shared [`place`](Stack::place). The two must stay
    /// identical or touches land on the wrong control.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let mut cursor = origin;
        for child in &mut self.children {
            let at = Stack::place_at(
                cursor,
                child.as_ref(),
                self.axis,
                self.alignment,
                self.measured,
            );
            child.interactions(at, out);
            cursor = self
                .axis
                .advance(cursor, self.axis.main(child.size()) + self.spacing);
        }
    }
}

/// A stack that keeps room for its flexible children: built by
/// [`VStack::keep_room`] or [`HStack::keep_room`].
pub struct KeepRoom<'a, M> {
    stack: Stack<'a, M>,
    least: i32,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for KeepRoom<'_, M> {}
impl<M> Node<M> for KeepRoom<'_, M> {
    fn measure(&mut self, available: Size) {
        self.stack.keep_room(available, self.least);
    }

    fn size(&self) -> Size {
        self.stack.measured
    }

    fn render(&self, origin: Point) {
        self.stack.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.stack.interactions(origin, out);
    }
}

impl<M> View<M> for KeepRoom<'_, M> {
    crate::view::primitive!(M);
}

/// Lays children out top to bottom.
///
/// ```rust
/// # use xpui::{Spacer, Text, VStack};
/// # xpui::testing::install();
/// # let _: VStack<()> =
/// VStack::new(20)
///     .push(Text::new("Title"))
///     .push(Spacer::new())
///     .push(Text::new("Footer"))
/// # ;
/// ```
pub struct VStack<'a, M>(Stack<'a, M>);

/// Lays children out left to right.
///
/// ```rust
/// # use xpui::testing::Node;
/// # use xpui::{HStack, Size, Spacer, Text};
/// # xpui::testing::install();
/// let mut row: HStack<()> =
///     HStack::new(8).push(Text::new("Wi-Fi")).push(Spacer::new()).push(Text::new("On"));
/// row.measure(Size::new(480, 800));
/// assert_eq!(row.size().width, 480, "the spacer takes what the words leave");
/// ```
pub struct HStack<'a, M>(Stack<'a, M>);

macro_rules! stack_impl {
    ($name:ident, $axis:expr_2021, $doc:literal) => {
        impl<'a, M: 'a> $name<'a, M> {
            #[doc = $doc]
            pub fn new(spacing: i32) -> Self {
                $name(Stack::new($axis, spacing))
            }

            /// A stack with room for exactly `count` children: for xpui's own
            /// widgets, which know how many they push.
            pub(crate) fn with_room(spacing: i32, count: usize) -> Self {
                $name(Stack::with_room($axis, spacing, count))
            }

            /// A stack for controls: [`CONTROL_SPACING`](crate::CONTROL_SPACING)
            /// apart, so the focus ring round one stays clear of the next.
            pub fn controls() -> Self {
                Self::new(crate::CONTROL_SPACING)
            }

            /// Positions children across the stacking axis, at
            /// [`Alignment::Start`] unless this is called.
            pub fn align(mut self, alignment: Alignment) -> Self {
                self.0.alignment = alignment;
                self
            }

            /// Keeps at least `least` pixels along the stack for each
            /// flexible child.
            ///
            /// When the fixed children leave less, they are measured again,
            /// in order, each against as much less as is missing, so a square
            /// board gives way to the keys under it rather than squeezing
            /// them. Push every child first.
            pub fn keep_room(self, least: i32) -> KeepRoom<'a, M> {
                KeepRoom {
                    stack: self.0,
                    least: least.max(0),
                }
            }

            /// Appends a child.
            ///
            /// Takes any view by value and boxes it internally, so callers
            /// never write `Box::new` to build a tree.
            pub fn push(mut self, child: impl View<M> + 'a) -> Self {
                View::lower(child, Seal).push_into(&mut self.0.children);
                self
            }

            /// Appends a child only when `condition` holds, so callers can
            /// build conditional trees without wrapping the whole chain in an
            /// `if`.
            pub fn push_if(self, condition: bool, child: impl View<M> + 'a) -> Self {
                if condition { self.push(child) } else { self }
            }

            /// Appends every view an iterator yields, for lists built at run
            /// time.
            ///
            /// The item type is uniform; mix types by boxing each to an
            /// [`AnyView`](crate::AnyView) first, which is itself a view.
            pub fn extend<E: View<M> + 'a>(self, children: impl IntoIterator<Item = E>) -> Self {
                children.into_iter().fold(self, Self::push)
            }
        }

        #[cfg(not(feature = "engine"))]
        impl<M> crate::view::engine::ANode<M> for $name<'_, M> {}
        impl<M> Node<M> for $name<'_, M> {
            /// Out of line: one copy of the move into the box, called from each
            /// place that boxes one, rather than the move inlined at each.
            #[inline(never)]
            fn into_box<'b>(self) -> alloc::boxed::Box<dyn Node<M> + 'b>
            where
                Self: Sized + 'b,
            {
                alloc::boxed::Box::new(self)
            }

            fn measure(&mut self, available: Size) {
                self.0.measure(available);
            }

            fn size(&self) -> Size {
                self.0.measured
            }

            fn render(&self, origin: Point) {
                self.0.render(origin);
            }

            fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
                self.0.interactions(origin, out);
            }
        }

        impl<M> View<M> for $name<'_, M> {
            crate::view::primitive!(M);
        }
    };
}

stack_impl!(
    VStack,
    Axis::Vertical,
    "A vertical stack with `spacing` pixels between children."
);
stack_impl!(
    HStack,
    Axis::Horizontal,
    "A horizontal stack with `spacing` pixels between children."
);

#[cfg(test)]
mod tests;
