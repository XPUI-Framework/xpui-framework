//! What a widget declares: the regions it owns, and the focus order over them.
//!
//! A widget never hit-tests. It declares the regions it owns and the message
//! each produces, and the runtime resolves one frame of input against that
//! list. What a declaration turns into is [`Trigger`](crate::view::Trigger);
//! see [`crate::screen`] for the resolution itself.

pub(crate) mod appear;
mod dismissal;
mod holds;
#[cfg(any(test, feature = "testing"))]
mod kept;
mod mapping;
mod reach;
pub(crate) mod resume;
mod scrolling;
mod secondary;
mod skipped;
mod stray;

#[cfg(any(test, feature = "testing"))]
pub(crate) use kept::Regions;

use alloc::vec::Vec;

use crate::geometry::Rect;
use crate::screen::{Holds, Scrolls};
use crate::view::Trigger;

/// Which kinds of input an interaction accepts.
///
/// This is what stops a finger resting on a button re-firing it every frame:
/// only [`InputMask::DRAG`] interactions are offered every held frame,
/// [`InputMask::LONG_PRESS`] acts once when a hold crosses the threshold, and
/// everything else acts once, on release.
#[derive(Copy, Clone, Debug)]
pub struct InputMask(u16);

impl InputMask {
    /// A tap: press and release inside the control.
    pub const TAP: InputMask = InputMask(1 << 0);
    /// Reachable by Up/Down, activated by Confirm.
    pub const FOCUS: InputMask = InputMask(1 << 1);
    /// Receives every frame the finger is down, with its position.
    pub const DRAG: InputMask = InputMask(1 << 2);
    /// A press held past the long-press threshold.
    ///
    /// The threshold is 500 ms, the delay before a held key starts repeating,
    /// so a held finger and a held key turn into a hold at the same moment. It
    /// fires once, while the finger is still down, and the release that ends
    /// it fires nothing. Declaring it is all a view does: the runtime times a
    /// held finger only on a tree that declares it.
    pub const LONG_PRESS: InputMask = InputMask(1 << 3);
    /// This control is moved one step at a time rather than fired.
    ///
    /// Three things follow from it, which is why it is a mask and not a
    /// property of the trigger: Left/Right nudge it while it holds focus,
    /// Confirm declines to fire it, and on a device with no Left/Right pair
    /// Confirm may open it for editing instead. A `Slider` and a `Stepper` both
    /// say yes. It is what lets keys drive a value without the screen wiring
    /// them to one particular control.
    pub const ADJUST: InputMask = InputMask(1 << 4);
    /// A swipe up, which a view that pages turns forward with.
    ///
    /// A swipe carries no position, so the first view on the screen to claim
    /// it takes it, after the screen's own
    /// [`on_swipe`](crate::Screen::on_swipe) declines; unclaimed, it moves
    /// focus. Nothing else about the region is touchable or focusable.
    pub const SWIPE_UP: InputMask = InputMask(1 << 5);
    /// A swipe down: see [`SWIPE_UP`](Self::SWIPE_UP).
    pub const SWIPE_DOWN: InputMask = InputMask(1 << 6);
    /// A double press of Confirm while the control holds focus, as the
    /// device's firmware tells one from two presses.
    ///
    /// Keys only: a finger's double tap is two taps. Where the device reports
    /// none ([`InputSource::double_pressed`](crate::host::InputSource::double_pressed)
    /// answers `false`), it never fires.
    pub const DOUBLE_PRESS: InputMask = InputMask(1 << 10);
    /// Not an input: the control asked for a finger's reach, the theme's
    /// minimum touch target around what it drew.
    pub(crate) const GROWN: InputMask = InputMask(1 << 7);
    /// Not an input: a focus stop that does nothing just now, as a page
    /// arrow at the last page. See [`Interactions::mark_from`].
    pub(crate) const IDLE: InputMask = InputMask(1 << 8);
    /// Not an input: the stop a screen opens on, from
    /// [`default_focus`](crate::Modifiers::default_focus).
    pub(crate) const PREFERRED: InputMask = InputMask(1 << 9);

    /// What an ordinary control wants: tappable, and reachable by button.
    pub const DEFAULT: InputMask = InputMask(Self::TAP.0 | Self::FOCUS.0);

    /// This mask with `other`'s bits added.
    pub const fn union(self, other: InputMask) -> InputMask {
        InputMask(self.0 | other.0)
    }

    /// This mask with `other`'s bits removed.
    pub const fn without(self, other: InputMask) -> InputMask {
        InputMask(self.0 & !other.0)
    }

    /// Whether every bit of `other` is set here.
    pub const fn contains(self, other: InputMask) -> bool {
        self.0 & other.0 == other.0
    }
}

impl core::ops::BitOr for InputMask {
    type Output = InputMask;

    fn bitor(self, rhs: InputMask) -> InputMask {
        self.union(rhs)
    }
}

/// One interactive region, as declared by the widget that owns it.
pub struct Interaction<M> {
    /// The region, in screen pixels: what the control drew.
    pub rect: Rect,
    /// Which kinds of input it accepts.
    pub mask: InputMask,
    /// What it produces when it fires.
    pub trigger: Trigger<M>,
}

/// Collects a tree's interactions, telling each one whether it has focus as it
/// is declared.
///
/// Focus is an index into the focusable interactions **in tree order**. A widget
/// learns its own state from the return value of
/// [`declare`](Interactions::declare) rather than being told in a later pass,
/// so there is no third walk to keep in step with `render`.
pub struct Interactions<M> {
    items: Vec<Interaction<M>>,
    focus: usize,
    focusable: usize,
    /// Set when a view captured input, carrying the focus index it would like
    /// while it is up. `None` means nothing captured this frame.
    captured: Option<usize>,
    /// Which view captured, as it [said](Interactions::identify_capture); 0
    /// when it did not.
    capture_identity: u32,
    /// What dismissing the capturing view sends. Cleared by every `capture`,
    /// so a dialog without one never inherits the dialog before it.
    dismissal: Option<M>,
    /// The dismissal is for Back only: a tap outside the capturing view does
    /// nothing. See [`dismiss_on_back`](Interactions::dismiss_on_back).
    back_only: bool,
    /// While true, declarations are ignored: the second pass of a frame that
    /// captures, so views behind a dialog are never told they hold focus.
    ignoring: bool,
    /// How far the scrolling view has been scrolled: the tree is rebuilt every
    /// frame, so a scroll view reads it here, as a widget reads its focus.
    scroll: i32,
    /// The scrolling viewport and the height of what it holds, published by the
    /// scroll view during the walk so the runtime can keep focus visible.
    viewport: Option<scrolling::Viewport>,
    /// How the runtime scrolls to the viewport: stored by
    /// [`set_viewport`](Interactions::set_viewport), so only a tree with a
    /// scroll view links the scrolling.
    scrolls: Option<Scrolls<M>>,
    /// How the runtime times a hold into a long press: stored when a region
    /// with [`InputMask::LONG_PRESS`] is declared, so only a tree with
    /// something that answers one links the timing.
    holds: Option<Holds<M>>,
    /// Whether the control that owns the current focus stop is the one being
    /// walked into. See [`Interactions::parent_focused`].
    parent_focused: bool,
    /// The open edit's working value, when one is open on the control at
    /// `focus`. See [`Interactions::is_editing`].
    ///
    /// **The framework's copy, not the screen's.** While an edit is open the
    /// screen's value does not move, so the control has to paint from this or
    /// paint a number that ignores the keys.
    editing: Option<i32>,
    /// The first 32 focusable controls that are secondary, a bit each.
    secondary: u32,
    /// The views that send a message as they come into sight, when any
    /// asks: see [`appear`](Interactions::appear).
    appeared: Option<alloc::boxed::Box<appear::Appeared<M>>>,
}

/// A focus index no declaration can ever have, meaning "the focus is not in
/// this subtree at all".
///
/// A tree would have to declare `usize::MAX` focusable regions to reach it, and
/// each one costs a `Vec` entry.
pub(crate) const NO_FOCUS: usize = usize::MAX;

impl<M> Interactions<M> {
    /// A collector for a tree whose focused control is at `focus`.
    pub fn new(focus: usize) -> Self {
        Interactions {
            items: Vec::new(),
            focus,
            focusable: 0,
            captured: None,
            capture_identity: 0,
            dismissal: None,
            back_only: false,
            scroll: 0,
            viewport: None,
            scrolls: None,
            holds: None,
            ignoring: false,
            parent_focused: false,
            editing: None,
            secondary: 0,
            appeared: None,
        }
    }

    /// A pass that ignores everything until a view calls
    /// [`capture`](Interactions::capture).
    ///
    /// The runtime uses this once it knows the frame contains a capturing view:
    /// a first pass finds out, a second collects only what is reachable.
    pub fn capturing(focus: usize) -> Self {
        Interactions {
            ignoring: true,
            ..Interactions::new(focus)
        }
    }

    /// Whether the focus is on a region declared after the first `from`
    /// focusable ones: read [`focusable_count`](Interactions::focusable_count)
    /// before walking a child, and ask this after, to learn whether anything
    /// inside it holds focus.
    pub fn focus_within(&self, from: usize) -> bool {
        !self.ignoring && (from..self.focusable).contains(&self.focus)
    }

    /// Registers an interaction, returning whether it currently holds focus.
    ///
    /// A mask with [`InputMask::LONG_PRESS`] also has the runtime time a held
    /// finger on this tree; a tree that declares none carries none of that.
    #[inline(always)]
    pub fn declare(&mut self, rect: Rect, mask: InputMask, trigger: Trigger<M>) -> bool {
        if mask.contains(InputMask::LONG_PRESS) {
            self.watch_long_presses();
        }
        self.declare_watched(rect, mask, trigger)
    }

    /// [`declare`](Interactions::declare), for a caller that has already
    /// watched for any long press its mask asks for.
    pub(crate) fn declare_watched(
        &mut self,
        rect: Rect,
        mask: InputMask,
        trigger: Trigger<M>,
    ) -> bool {
        if self.ignoring {
            self.keep_back(rect, mask, trigger);
            return false;
        }

        let focused = mask.contains(InputMask::FOCUS) && {
            let mine = self.focusable;
            self.focusable += 1;
            mine == self.focus
        };

        self.items.push(Interaction {
            rect,
            mask,
            trigger,
        });
        focused
    }

    /// Discards everything declared so far: this view is the only thing
    /// reachable while it is present.
    ///
    /// A dialog drawn over a list shares the list's tree, so without this the
    /// side buttons would walk out of the dialog and into the rows behind it —
    /// invisible on screen, and wrong. Called by a capturing view *before* it
    /// declares its own regions, since the tree is walked in draw order and
    /// everything behind has therefore already been collected.
    ///
    /// `preferred_focus` is where focus should sit while the view is up: a
    /// picker opens on the value already chosen.
    pub fn capture(&mut self, preferred_focus: usize) {
        self.items.clear();
        self.focusable = 0;
        self.secondary = 0;
        self.captured = Some(preferred_focus);
        self.capture_identity = 0;
        self.dismissal = None;
        self.back_only = false;
        self.ignoring = false;
    }

    /// Says which view just captured input, so that a different one taking its
    /// place in a later frame is adopted afresh: focus opens on its own
    /// preference rather than staying where the first left it. Called after
    /// [`capture`](Interactions::capture), which clears it.
    pub(crate) fn identify_capture(&mut self, identity: u32) {
        self.capture_identity = identity;
    }

    /// Which view captured input, as it said; 0 when it did not.
    pub(crate) fn capture_identity(&self) -> u32 {
        self.capture_identity
    }

    /// Whether a view has captured input so far this pass.
    pub(crate) fn has_captured(&self) -> bool {
        self.captured.is_some()
    }

    /// Whether the control being walked into is the one holding focus.
    ///
    /// **For a widget that declares no focus stop of its own.** A `Stepper`
    /// takes one stop for the whole control and embeds a track that takes
    /// none, so the track has nothing to learn from its own declaration and
    /// asks the control that wrapped it instead.
    pub fn parent_focused(&self) -> bool {
        self.parent_focused
    }

    /// Says the subtree about to be walked belongs to a focused control.
    ///
    /// Set around the walk and put back afterwards, so a second control further
    /// down the tree does not inherit the answer.
    pub fn set_parent_focused(&mut self, focused: bool) {
        self.parent_focused = focused;
    }

    /// Whether the control at `focus` is open for editing.
    ///
    /// The runtime owns the edit; a widget cannot know from its own declaration
    /// that the keys have changed meaning. **A widget's question, not a
    /// screen's**: here rather than on `Screen` so a value widget can paint
    /// the working copy, and off the screen's path so the mode stays the
    /// framework's.
    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The open edit's working value, for the control the edit is open on.
    ///
    /// A control that holds focus while this is `Some` **is** that control —
    /// there is one focus — so it paints this rather than the value it was
    /// built with.
    pub fn editing_value(&self) -> Option<i32> {
        self.editing
    }

    /// Says the focused control is open, for the runtime that opened it.
    pub(crate) fn editing(mut self, open: Option<i32>) -> Self {
        self.editing = open;
        self
    }

    /// How many interactions have been declared so far.
    ///
    /// A container uses this to find the ones its own child added.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Withdraws `mask` from every interaction declared since `from` that falls
    /// outside `visible`.
    ///
    /// A scrolled-away control keeps its focus stop, so it can still be
    /// reached, but stops accepting touches aimed at whatever now occupies that
    /// part of the screen.
    pub fn restrict_outside(&mut self, from: usize, visible: Rect, mask: InputMask) {
        for item in self.items.iter_mut().skip(from) {
            if !item.rect.intersects(visible) {
                item.mask = item.mask.without(mask);
            }
        }
    }

    /// The focus index a capturing view asked for, or `None` if none captured.
    pub fn captured_focus(&self) -> Option<usize> {
        self.captured
    }

    /// How many interactions can hold focus.
    ///
    /// The runtime wraps its cursor on this.
    pub fn focusable_count(&self) -> usize {
        self.focusable
    }

    /// Everything declared so far, in tree order.
    pub fn items(&self) -> &[Interaction<M>] {
        &self.items
    }

    /// Whether nothing has been declared.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
