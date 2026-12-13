//! Folding a mapped sub-component's declarations into its parent's.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::{Interaction, Interactions, NO_FOCUS};
use crate::view::Trigger;

impl<M> Interactions<M> {
    /// A collector for a sub-component, positioned so its focus numbering
    /// continues this one's. A mapped component's controls therefore sit in the
    /// parent's focus order exactly where they appear in the tree.
    ///
    /// **Everything a widget can ask crosses with it.** A sub-component is a
    /// tree like any other: a `Slider` inside one has to learn that it holds
    /// focus, that the control wrapping it does, and that an edit is open on
    /// it, or it paints the screen's value while the keys move a copy it
    /// cannot see.
    pub(crate) fn child<N>(&self) -> Interactions<N> {
        // `saturating_sub` would answer `0` when the focus is *behind* this
        // subtree, telling the first thing inside it that it holds a focus that
        // is somewhere above. `NO_FOCUS` is the honest answer: nothing here.
        let focus = self.focus.checked_sub(self.focusable).unwrap_or(NO_FOCUS);
        Interactions {
            items: Vec::new(),
            focus,
            focusable: 0,
            captured: None,
            capture_identity: 0,
            dismissal: None,
            back_only: false,
            scroll: self.scroll,
            viewport: None,
            scrolls: None,
            holds: None,
            ignoring: self.ignoring,
            parent_focused: self.parent_focused,
            editing: self.editing,
            secondary: 0,
            appeared: None,
        }
    }

    /// Folds a sub-component's interactions in, translating its messages.
    pub(crate) fn absorb<N: 'static>(
        &mut self,
        inner: Interactions<N>,
        convert: impl Fn(N) -> M + Copy + 'static,
    ) where
        M: 'static,
    {
        // A long press inside is one here: the parent times the hold.
        if inner.holds.is_some() {
            self.watch_long_presses();
        }
        if let Some(appeared) = inner.appeared {
            self.absorb_appeared(*appeared, convert);
        }
        for item in inner.items {
            let trigger = match item.trigger {
                Trigger::Message(message) => Trigger::Message(convert(message)),
                Trigger::Located(make) => Trigger::Located(Box::new(move |at| convert(make(at)))),
                Trigger::Back => Trigger::Back,
                Trigger::Adjust(adjust) => Trigger::Adjust(Box::new(adjust.map(convert))),
            };
            self.items.push(Interaction {
                rect: item.rect,
                mask: item.mask,
                trigger,
            });
        }
        // Its secondary controls, at their places in this order.
        let shifted = u32::try_from(self.focusable)
            .ok()
            .and_then(|places| inner.secondary.checked_shl(places));
        self.secondary |= shifted.unwrap_or(0);
        self.focusable += inner.focusable;
    }
}
