//! Walking part of a tree again on its own, as the whole walk reached it.

use super::Interactions;

/// Where a walk was when it reached part of the tree: enough to walk that
/// part again on its own, into a table of its own, and have it learn what it
/// learned the first time (whether it holds the focus, a value being
/// edited).
#[derive(Copy, Clone, Default)]
pub(crate) struct Resume {
    focus: usize,
    focusable: usize,
    ignoring: bool,
    parent_focused: bool,
    editing: Option<i32>,
    scroll: i32,
}

impl<M> Interactions<M> {
    /// Where this walk is, for [`resumed`](Interactions::resumed).
    pub(crate) fn resume(&self) -> Resume {
        Resume {
            focus: self.focus,
            focusable: self.focusable,
            ignoring: self.ignoring,
            parent_focused: self.parent_focused,
            editing: self.editing,
            scroll: self.scroll,
        }
    }

    /// A table for walking again, on its own, the part of the tree a walk
    /// had reached at `resume`.
    pub(crate) fn resumed(resume: Resume) -> Self {
        let mut out = Interactions::new(resume.focus);
        out.focusable = resume.focusable;
        out.ignoring = resume.ignoring;
        out.parent_focused = resume.parent_focused;
        out.editing = resume.editing;
        out.scroll = resume.scroll;
        out
    }

    /// Drops what has been declared, keeping the count of focusable ones:
    /// a walk again for drawing needs only what each part learned.
    pub(crate) fn forget(&mut self) {
        self.items.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Rect;
    use crate::view::{InputMask, Trigger};

    /// A walk resumed where another was learns what that one learned: the
    /// second focusable control holds the focus in both.
    #[test]
    fn a_resumed_walk_finds_the_focus_where_the_whole_one_did() {
        let mut whole = Interactions::<u8>::new(1);
        let rect = Rect::new(0, 0, 1, 1);
        assert!(!whole.declare(rect, InputMask::FOCUS, Trigger::Message(0)));
        let mut part = Interactions::resumed(whole.resume());
        assert!(whole.declare(rect, InputMask::FOCUS, Trigger::Message(1)));
        assert!(part.declare(rect, InputMask::FOCUS, Trigger::Message(1)));
        part.forget();
        assert!(part.items().is_empty());
    }
}
