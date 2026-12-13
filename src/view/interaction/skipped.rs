//! Focus stops counted but not declared: the rows a lazy stack keeps out of
//! the table because they are out of sight.
//!
//! A focus index counts every stop in tree order, declared or not, so a row's
//! index is the same wherever the list is scrolled. The rows not declared are
//! one entry in the table, with no input and no place on the screen, that
//! says how many stops they stand for.

use super::{InputMask, Interaction, Interactions};
use crate::geometry::{Point, Rect, Size};
use crate::view::Trigger;

/// The row a skip entry sits on: one no declared region starts on.
const SKIPPED: i32 = i32::MIN;

impl<M> Interaction<M> {
    /// How many places in the focus order this entry takes: one for a
    /// focusable control, as many as it skipped for a skip, none otherwise.
    /// A control's index is the sum of the places before it.
    #[inline(always)]
    fn stops(&self) -> usize {
        self.skipped() + usize::from(self.mask.contains(InputMask::FOCUS))
    }

    /// How many focus stops this entry stands for without declaring them: 0
    /// for a region a view declared.
    #[inline(always)]
    fn skipped(&self) -> usize {
        let marked = self.rect.origin.y == SKIPPED && self.mask.0 == 0;
        match marked {
            true => usize::try_from(self.rect.origin.x).unwrap_or(0),
            false => 0,
        }
    }
}

impl<M> Interactions<M> {
    /// Counts `stops` focus stops without declaring them: rows out of sight
    /// keep their places in the focus order, so the first one declared after
    /// them has the index it would have had.
    pub(crate) fn skip(&mut self, stops: usize) {
        if self.ignoring || stops == 0 {
            return;
        }
        self.focusable += stops;
        self.items.push(Interaction {
            rect: Rect {
                origin: Point::new(i32::try_from(stops).unwrap_or(i32::MAX), SKIPPED),
                size: Size::ZERO,
            },
            mask: InputMask(0),
            trigger: Trigger::Back,
        });
    }

    /// The focus index this walk was given: where a lazy stack finds which of
    /// its rows holds focus before building any.
    pub(crate) fn focus_stop(&self) -> usize {
        self.focus
    }

    /// Whether declarations count: false in the pass behind a dialog.
    pub(crate) fn counts(&self) -> bool {
        !self.ignoring
    }

    /// **The one map from a focus index to the control declared there**: each
    /// focusable control with its index in the focus order, skipped stops
    /// counted. Every place that turns an index into a control, or a control
    /// into an index, asks this.
    pub(crate) fn focusables(&self) -> Focusables<'_, M> {
        Focusables {
            items: self.items.iter(),
            next: 0,
        }
    }
}

/// What [`Interactions::focusables`] walks: the table, and the index the next
/// focusable control has.
pub(crate) struct Focusables<'a, M> {
    items: core::slice::Iter<'a, Interaction<M>>,
    next: usize,
}

impl<'a, M> Iterator for Focusables<'a, M> {
    type Item = (usize, &'a Interaction<M>);

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        for item in self.items.by_ref() {
            let index = self.next + item.skipped();
            self.next += item.stops();
            if self.next > index {
                return Some((index, item));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Rect = Rect {
        origin: Point::new(0, 0),
        size: Size {
            width: 10,
            height: 10,
        },
    };

    /// A control after skipped stops has the index it would have had, and
    /// the skip itself is no control.
    #[test]
    fn a_skip_keeps_the_places_after_it() {
        let mut table = Interactions::<u8>::new(5);
        assert!(!table.declare(AT, InputMask::DEFAULT, Trigger::Message(0)));
        table.skip(4);
        assert!(table.declare(AT, InputMask::DEFAULT, Trigger::Message(5)));
        assert_eq!(table.focusable_count(), 6);
        let indices: alloc::vec::Vec<usize> = table.focusables().map(|(index, _)| index).collect();
        assert_eq!(indices, [0, 5]);
        assert_eq!(table.items()[1].skipped(), 4);
        assert_eq!(table.items()[0].skipped(), 0);
    }

    /// Nothing is skipped while a dialog's pass ignores the tree behind it.
    #[test]
    fn an_ignoring_pass_skips_nothing() {
        let mut table = Interactions::<u8>::capturing(0);
        table.skip(3);
        assert_eq!(table.focusable_count(), 0);
        assert!(table.is_empty());
    }
}
