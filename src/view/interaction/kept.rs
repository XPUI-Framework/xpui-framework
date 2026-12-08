//! Under `testing`, what the runtime checks a paint's table against: see
//! `Runtime::check_kept`.

use alloc::vec::Vec;

use super::Interactions;
use crate::geometry::Rect;
use crate::view::Trigger;

/// What a table declares, without its messages: a message type need not be
/// comparable, and the runtime that keeps this is not generic over one.
#[derive(PartialEq, Debug)]
pub(crate) struct Regions {
    /// The focus, scroll and open edit the table was built with: the three
    /// things the runtime owns that a tree reads.
    built_for: (usize, i32, Option<i32>),
    /// Each region's rectangle, mask and kind of trigger, in order.
    items: Vec<(Rect, u8, u8)>,
    focusable: usize,
    captured: Option<usize>,
    capture_identity: u32,
    viewport: Option<(Rect, i32)>,
}

impl Regions {
    /// Whether these were declared with focus at `focus`, the content
    /// scrolled by `scroll` and `editing` open.
    pub(crate) fn built_for(&self, focus: usize, scroll: i32, editing: Option<i32>) -> bool {
        self.built_for == (focus, scroll, editing)
    }
}

impl<M> Interactions<M> {
    /// What this table declares, for [`Regions`] to compare.
    pub(crate) fn regions(&self) -> Regions {
        let kind = |trigger: &Trigger<M>| match trigger {
            Trigger::Message(_) => 0,
            Trigger::Adjust(_) => 1,
            Trigger::Located(_) => 2,
            Trigger::Back => 3,
        };
        Regions {
            built_for: (self.focus, self.scroll, self.editing),
            items: self
                .items
                .iter()
                .map(|item| (item.rect, item.mask.0, kind(&item.trigger)))
                .collect(),
            focusable: self.focusable,
            captured: self.captured,
            capture_identity: self.capture_identity,
            viewport: self.viewport,
        }
    }
}
