//! Where a screen opens, and where focus does not land: a tag it does not
//! open on while it has another control, a page arrow that cannot turn, and
//! the control the screen named to open on.

use super::{InputMask, Interactions, Trigger};
use crate::geometry::Rect;

impl<M> Interactions<M> {
    /// [`declare_watched`](Interactions::declare_watched), for a control a
    /// screen does not open on while it has another, such as a tag.
    pub(crate) fn declare_secondary(
        &mut self,
        rect: Rect,
        mask: InputMask,
        trigger: Trigger<M>,
    ) -> bool {
        let index = self.focusable;
        let focused = self.declare_watched(rect, mask, trigger);
        if self.focusable > index && index < 32 {
            self.secondary |= 1 << index;
        }
        focused
    }

    /// How many entries are declared so far: where a view's own begin, for
    /// [`mark_from`](Interactions::mark_from).
    pub(crate) fn declared(&self) -> usize {
        self.items.len()
    }

    /// Adds `mark` to the focus stops declared from entry `start` on, every
    /// one or the first only. [`InputMask::IDLE`]: a control that does
    /// nothing just now, as a page arrow at the last page; focus does not land
    /// on one, opening, walking or following its control, but one that holds
    /// focus as it goes idle keeps it, so Confirm held on the way on stays at
    /// the last page. [`InputMask::PREFERRED`]: where the screen opens.
    pub(crate) fn mark_from(&mut self, start: usize, mark: InputMask, first_only: bool) {
        let stops = self.items.iter_mut().skip(start);
        for item in stops.filter(|item| item.mask.contains(InputMask::FOCUS)) {
            item.mask = item.mask.union(mark);
            if first_only {
                break;
            }
        }
    }

    /// Whether the stop at `index` is idle: see
    /// [`mark_from`](Interactions::mark_from).
    pub(crate) fn is_idle(&self, index: usize) -> bool {
        self.focusables()
            .any(|(at, item)| at == index && item.mask.contains(InputMask::IDLE))
    }

    /// Whether any stop is idle.
    pub(crate) fn has_idle(&self) -> bool {
        self.items
            .iter()
            .any(|item| item.mask.contains(InputMask::IDLE))
    }

    /// The idle stops among the first 32, a bit each, for a walk that skips
    /// them. An idle stop past the 32nd is not in it: a walk lands on one.
    pub(crate) fn idle_stops(&self) -> u32 {
        let mut idle = 0;
        for (index, item) in self.focusables() {
            if index < 32 && item.mask.contains(InputMask::IDLE) {
                idle |= 1 << index;
            }
        }
        idle
    }

    /// The first stop marked [`PREFERRED`](InputMask::PREFERRED), the
    /// screen's default; `None` when it shows none.
    pub(crate) fn preferred(&self) -> Option<usize> {
        self.focusables()
            .find(|(_, item)| item.mask.contains(InputMask::PREFERRED))
            .map(|(index, _)| index)
    }

    /// The stop a screen opens on: the first marked
    /// [`PREFERRED`](InputMask::PREFERRED), else the first that is neither
    /// secondary nor idle; [`focusable_count`](Interactions::focusable_count)
    /// when there is none. Past the 32nd, every stop counts as neither (the
    /// masks hold a bit for each of the first 32): a screen whose first 32
    /// stops are all secondary or idle, which lazy rows skipped can make,
    /// opens on the 33rd, whatever it is.
    pub(crate) fn first_primary(&self) -> usize {
        match self.preferred() {
            Some(index) => index,
            None => {
                ((self.secondary | self.idle_stops()).trailing_ones() as usize).min(self.focusable)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::Rect;
    use crate::view::{InputMask, Interactions, Trigger};

    /// A screen opens past an idle stop, and on the first stop named the
    /// default wherever it is.
    #[test]
    fn a_screen_opens_past_an_idle_stop_or_on_the_one_named() {
        let mut table = Interactions::<u8>::new(0);
        let at = Rect::new(0, 0, 10, 10);
        for message in 0..3 {
            table.declare(at, InputMask::DEFAULT, Trigger::Message(message));
        }
        table.mark_from(0, InputMask::IDLE, true);
        assert_eq!(table.first_primary(), 1, "past the idle stop");
        table.mark_from(2, InputMask::PREFERRED, true);
        assert_eq!(table.first_primary(), 2, "the one named");
    }
}
