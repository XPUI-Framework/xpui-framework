//! One focus stop over a whole value control, moved by Left and Right.

use crate::geometry::{Point, Size};
use crate::view::{Element, InputMask, Interactions, Node, Reading, Stacking, Trigger};

/// What an [`Adjustable`]'s stop sends, kept as its parts so a fresh trigger
/// is built on every walk of the tree.
enum Recipe<M> {
    /// An absolute value: [`Trigger::value`].
    Value(fn(i32) -> M, Reading),
    /// A relative step, with the setter an open edit commits through:
    /// [`Trigger::step`].
    Step(fn(i32) -> M, Option<fn(i32) -> M>, Reading),
}

impl<M> Recipe<M> {
    fn trigger(&self) -> Trigger<M> {
        match *self {
            Recipe::Value(make, reading) => Trigger::value(make, reading),
            Recipe::Step(step, set, reading) => Trigger::step(step, set, reading),
        }
    }
}

/// A view that is one adjustable focus stop: built by
/// [`adjustable`](crate::Modifiers::adjustable).
///
/// Up and Down stop on it once, and Left and Right move its value. The stop
/// covers the whole view, so scrolling to it brings its name and number into
/// sight with the track; touch is left to what is inside, which learns from
/// [`Interactions::parent_focused`] whether the keys are on it.
pub struct Adjustable<V, M> {
    child: V,
    recipe: Option<Recipe<M>>,
}

impl<V, M> Adjustable<V, M> {
    /// `child` as one stop sending `make(value)` for the value the keys move
    /// it to, from `reading`.
    pub(crate) fn new(child: V, make: fn(i32) -> M, reading: Reading) -> Self {
        Adjustable {
            child,
            recipe: Some(Recipe::Value(make, reading)),
        }
    }

    /// `child` as one stop sending `step(-1)` or `step(1)`, committing an open
    /// edit through `set`.
    pub(crate) fn stepped(
        child: V,
        step: fn(i32) -> M,
        set: Option<fn(i32) -> M>,
        reading: Reading,
    ) -> Self {
        Adjustable {
            child,
            recipe: Some(Recipe::Step(step, set, reading)),
        }
    }

    /// `child` with no stop: nothing could change it, and what is inside is
    /// told the keys are not on it.
    pub(crate) fn inert(child: V) -> Self {
        Adjustable {
            child,
            recipe: None,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Adjustable<V, M> {}
impl<V: Node<M>, M> Node<M> for Adjustable<V, M> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        // Declared before the child, so what is inside can be told whether
        // the keys are on it: it takes no focus of its own to learn it from.
        let bounds = self.child.bounds(origin);
        let mask = InputMask::FOCUS.union(InputMask::ADJUST);
        let focused = match &self.recipe {
            Some(recipe) => out.declare(bounds, mask, recipe.trigger()),
            None => false,
        };
        let outer = out.parent_focused();
        out.set_parent_focused(focused);
        self.child.interactions(origin, out);
        out.set_parent_focused(outer);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Adjustable<V, M> {}
impl<V: Node<M>, M> Element<M> for Adjustable<V, M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::{Point, Rect, Size};
    use crate::host::ControlState;
    use crate::testing::{self, DrawOp, Node};
    use crate::view::{InputMask, Interactions, Reading};
    use crate::{Modifiers, Slider, Text};

    /// The state a track inside a `.adjustable` stop is drawn in, with focus
    /// on `focus`; and the stop's declarations.
    fn walked(focus: usize) -> (ControlState, Interactions<u8>, Rect) {
        testing::install();
        testing::reset();
        let reading = Reading { value: 3, max: 10 };
        let track = Slider::new(reading).on_change(|_| 1).without_focus();
        let control = vstack![0; Text::new("Light"), track].adjustable(|_| 2, reading);
        let mut node = testing::lower::<u8>(control);
        node.measure(Size::new(200, 200));
        let mut out = Interactions::new(focus);
        node.interactions(Point::new(5, 6), &mut out);
        assert!(!out.parent_focused(), "the outer flag is put back");
        node.render(Point::new(5, 6));
        let state = testing::ops_log()
            .into_iter()
            .find_map(|op| match op {
                DrawOp::Slider { state, .. } => Some(state),
                _ => None,
            })
            .expect("the track is drawn");
        let bounds = Rect {
            origin: Point::new(5, 6),
            size: node.size(),
        };
        (state, out, bounds)
    }

    /// One stop, over the whole view, that the keys adjust; the touch stays
    /// with the track inside, which is told whether the keys are on it.
    #[test]
    fn one_stop_over_the_whole_view_tells_what_is_inside() {
        let (state, out, bounds) = walked(0);
        assert_eq!(out.focusable_count(), 1, "one stop");
        let stop = &out.items()[0];
        assert_eq!(stop.rect, bounds, "over the label and the track");
        assert_eq!(stop.mask, InputMask::FOCUS.union(InputMask::ADJUST));
        assert_eq!(stop.trigger.current_value(), Some(3));
        let touch = &out.items()[1];
        assert_eq!(touch.mask, InputMask::TAP.union(InputMask::DRAG));
        assert_eq!(state, ControlState::Focused, "the keys are on it");
        let (elsewhere, _, _) = walked(1);
        assert_eq!(elsewhere, ControlState::Idle, "the keys are elsewhere");
    }
}
