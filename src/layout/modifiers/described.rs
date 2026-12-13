//! A component's report of itself, for tests that read a screen by name.

#[cfg(feature = "inspect")]
use crate::geometry::{Point, Rect, Size};
#[cfg(feature = "inspect")]
use crate::host::inspect::Num;
#[cfg(feature = "inspect")]
use crate::view::{Interactions, Node, Stacking, View};
#[cfg(feature = "inspect")]
use words::Words;

#[cfg(feature = "inspect")]
mod words;

/// What a component reports of itself with the `inspect` feature: its kind,
/// its label and its state.
///
/// Without the feature it is empty, and
/// [`describe`](crate::Modifiers::describe) leaves the view as it was.
///
/// ```rust
/// # use xpui::testing::{self, Node};
/// # use xpui::{Description, Modifiers, Point, Size, Text};
/// testing::install();
/// let what = Description::new("gauge", "Battery").state("level", "72").whole();
/// let mut gauge = testing::lower(Modifiers::<()>::describe(Text::new("72%"), what));
/// gauge.measure(Size::new(480, 800));
/// gauge.render(Point::ORIGIN);
/// let read = testing::descriptions().into_iter().find(|it| it.kind == "gauge").unwrap();
/// assert_eq!((read.label.as_str(), read.prop("level")), ("Battery", Some("72")));
/// ```
#[cfg(feature = "inspect")]
pub struct Description {
    /// `kind\0label`, then `\0key\0value` for each state, kept off the heap
    /// while there is room: nothing for a report of no kind, label or state.
    /// A `\0` of a label's or a value's own is kept as a space.
    text: Words,
    /// Which of [`FOCUS`], [`FOCUS_INDEX`], [`WHOLE`], [`CONTROL`] and
    /// [`VALUE`] are set.
    flags: u8,
}

/// `focused` reported last, `yes` while something inside holds the focus.
#[cfg(feature = "inspect")]
const FOCUS: u8 = 1;
/// `focused` reported last as the index of the stop inside that holds it.
#[cfg(feature = "inspect")]
const FOCUS_INDEX: u8 = 2;
/// The report stands for the whole view, its children's left out.
#[cfg(feature = "inspect")]
const WHOLE: u8 = 4;
/// `state` reports what the keys are doing to the control.
#[cfg(feature = "inspect")]
const CONTROL: u8 = 8;
/// The `value` and `max` states are a value control's, reported after the
/// others, the value following an open edit.
#[cfg(feature = "inspect")]
const VALUE: u8 = 16;
/// [`Described`]'s own: the keys are on the control, focus inside it or on
/// the stop of a larger control it is part of.
#[cfg(feature = "inspect")]
const HOLDS: u8 = 32;
/// [`Described`]'s own: an edit is open on the control, its value `edit`.
#[cfg(feature = "inspect")]
const EDITING: u8 = 64;

/// What a component reports of itself: nothing, without the `inspect` feature.
#[cfg(not(feature = "inspect"))]
pub struct Description;

#[cfg(feature = "inspect")]
impl Description {
    /// Appends `key` as `value`.
    fn add(&mut self, key: &'static str, value: &str) {
        // A report of no kind or label so far holds nothing: its two, empty.
        if self.text.is_empty() {
            self.text.separate();
        }
        self.text.separate();
        self.text.push(key);
        self.text.separate();
        self.text.push(value);
    }

    /// With `flag` set.
    fn with(mut self, flag: u8) -> Self {
        self.flags |= flag;
        self
    }
}

impl Description {
    /// A component of `kind` (`button`, `badge`) labelled `label`.
    #[inline(always)]
    pub fn new(kind: &'static str, label: &str) -> Self {
        #[cfg(feature = "inspect")]
        {
            let mut report = Description {
                text: Words::EMPTY,
                flags: 0,
            };
            if !kind.is_empty() || !label.is_empty() {
                report.text.push(kind);
                report.text.separate();
                report.text.push(label);
            }
            report
        }
        #[cfg(not(feature = "inspect"))]
        {
            let _ = (kind, label);
            Description
        }
    }

    /// With `key` reported as `value`.
    ///
    /// A description reports at most six states, those XPUI adds for a
    /// control's value, state and focus included; a debug build panics as a
    /// seventh is drawn.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn state(mut self, key: &'static str, value: &str) -> Self {
        #[cfg(feature = "inspect")]
        self.add(key, value);
        #[cfg(not(feature = "inspect"))]
        let _ = (key, value);
        self
    }

    /// Standing for the whole view: what the view's children report is left
    /// out, so a component built of `Text` and shapes reports as one thing.
    #[inline(always)]
    pub fn whole(self) -> Self {
        #[cfg(feature = "inspect")]
        return self.with(WHOLE);
        #[cfg(not(feature = "inspect"))]
        self
    }

    /// No report, and none from the view's children: a component that
    /// reports nothing of itself, built of parts that would.
    #[inline(always)]
    pub fn none() -> Self {
        Description::new("", "").whole()
    }

    /// With `value` and `max` reported, for a value control: the value is
    /// the open edit's while the keys are on the control, since the screen
    /// is not told it until the edit is confirmed.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn value(mut self, value: i32, max: i32) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.add("value", Num::new(value).as_str());
            self.add("max", Num::new(max).as_str());
            self.flags |= VALUE;
        }
        #[cfg(not(feature = "inspect"))]
        let _ = (value, max);
        self
    }

    /// With `state` reported after the value, for a value control: `idle`,
    /// `focused` while the keys are on it, or `editing` while an edit is open
    /// on it.
    #[inline(always)]
    pub fn control_state(self) -> Self {
        #[cfg(feature = "inspect")]
        return self.with(CONTROL);
        #[cfg(not(feature = "inspect"))]
        self
    }

    /// With `focused` reported last, the index of the stop inside that holds
    /// the key focus, counted from 0, or `-1` while none does: which tab of
    /// a row of them, when each is one stop.
    #[inline(always)]
    pub fn focused_index(self) -> Self {
        #[cfg(feature = "inspect")]
        return self.with(FOCUS_INDEX);
        #[cfg(not(feature = "inspect"))]
        self
    }

    /// With `focused` reported last, `yes` while something inside holds the
    /// key focus.
    #[inline(always)]
    pub fn focus(self) -> Self {
        #[cfg(feature = "inspect")]
        return self.with(FOCUS);
        #[cfg(not(feature = "inspect"))]
        self
    }
}

/// How many states one report sends, at most: its own and the ones
/// [`Described`] adds (`value`, `max`, `state`, `focused`). No component
/// sends more than four.
#[cfg(feature = "inspect")]
const STATES: usize = 6;

/// A view and its report: built by [`describe`](crate::Modifiers::describe).
///
/// The report's fields, not the report: in a test build every reported view
/// is one of these, so each byte here is one more on the stack and the heap
/// than the shipped build needs.
#[cfg(feature = "inspect")]
pub struct Described<V> {
    child: V,
    /// The report's text.
    text: Words,
    /// The open edit's value, while [`EDITING`] is set.
    edit: i32,
    /// Which stop inside holds focus, counted from the first inside; `-1`
    /// while none does.
    focused_at: i16,
    /// The report's flags, and [`HOLDS`] and [`EDITING`].
    flags: u8,
}

#[cfg(feature = "inspect")]
impl<V> Described<V> {
    pub(crate) fn new(child: V, report: Description) -> Self {
        Described {
            child,
            text: report.text,
            edit: 0,
            focused_at: -1,
            flags: report.flags,
        }
    }
}

/// Reports `text` (a [`Description`]'s) at `bounds`, with what the last frame's
/// interactions left of the focus. Out of line, and one function for every
/// view: its locals are gone before the view's children render.
#[cfg(feature = "inspect")]
#[inline(never)]
fn describe(
    text: &str,
    flags: u8,
    bounds: Rect,
    (holds, focused_at, edit): (bool, i16, Option<i32>),
) {
    let mut rest = text;
    let (kind, label) = (part(&mut rest), part(&mut rest));
    let edit = edit.map(Num::new);
    let at = Num::new(i32::from(focused_at));
    let mut states = [("", ""); STATES];
    let mut count = 0;
    let mut add = |key, value| {
        debug_assert!(count < STATES, "a report of more than {STATES} states");
        if let Some(slot) = states.get_mut(count) {
            *slot = (key, value);
            count += 1;
        }
    };
    let (mut value, mut max) = (None, None);
    while !rest.is_empty() {
        let (key, state) = (part(&mut rest), part(&mut rest));
        match (flags & VALUE != 0, key) {
            (true, "value") => value = Some(state),
            (true, "max") => max = Some(state),
            _ => add(key, state),
        }
    }
    if let (Some(value), Some(max)) = (value, max) {
        add("value", edit.as_ref().map_or(value, Num::as_str));
        add("max", max);
    }
    if flags & CONTROL != 0 {
        let state = match (holds, edit.is_some()) {
            (true, true) => "editing",
            (true, false) => "focused",
            (false, _) => "idle",
        };
        add("state", state);
    }
    if flags & FOCUS_INDEX != 0 {
        add("focused", at.as_str());
    } else if flags & FOCUS != 0 {
        add("focused", crate::host::inspect::yes(focused_at >= 0));
    }
    // A view that takes no room draws nothing, and is not there to read.
    if !kind.is_empty() && !bounds.size.is_empty() {
        crate::host::Renderer::describe(kind, bounds, label, &states[..count]);
    }
}

/// The part of `rest` up to its first `\0`, or all of it, and `rest` moved
/// past that.
#[cfg(feature = "inspect")]
fn part<'t>(rest: &mut &'t str) -> &'t str {
    let end = rest
        .bytes()
        .position(|byte| byte == 0)
        .unwrap_or(rest.len());
    let (part, after) = rest.split_at(end);
    *rest = after.get(1..).unwrap_or("");
    part
}

#[cfg(all(feature = "inspect", not(feature = "engine")))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Described<V> {}
#[cfg(feature = "inspect")]
impl<V: Node<M>, M> Node<M> for Described<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        if !self.text.is_empty() {
            let bounds = Rect {
                origin,
                size: self.child.size(),
            };
            let holds = self.flags & HOLDS != 0;
            let edit = (self.flags & EDITING != 0).then_some(self.edit);
            let keys = (holds, self.focused_at, edit);
            self.text
                .read(|text| describe(text, self.flags, bounds, keys));
        }
        match self.flags & WHOLE != 0 {
            true => crate::host::inspect::silently(|| self.child.render(origin)),
            false => self.child.render(origin),
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        let outer = out.parent_focused();
        self.child.interactions(origin, out);
        let focused = out.focus_within(before);
        // Focus is within from every stop up to the focused one: how many
        // stops past the first that holds is the focused one's index.
        self.focused_at = match focused {
            true => (1..)
                .take_while(|step| out.focus_within(before + step))
                .count()
                .try_into()
                .unwrap_or(i16::MAX),
            false => -1,
        };
        let holds = outer || focused;
        let edit = holds.then(|| out.editing_value()).flatten();
        self.flags &= !(HOLDS | EDITING);
        if holds {
            self.flags |= HOLDS;
        }
        if let Some(value) = edit {
            self.flags |= EDITING;
            self.edit = value;
        }
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(feature = "inspect")]
impl<V: Node<M>, M> View<M> for Described<V> {
    crate::view::primitive!(M);
}

#[cfg(all(test, feature = "inspect"))]
mod tests;
