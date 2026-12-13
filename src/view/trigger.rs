//! What a declaration turns into: the message a touch or a key produces.
//!
//! A widget says *what kind of thing* it is — a row, an absolute value, a
//! relative nudge — and the runtime turns one frame of input into the screen's
//! own message. Separate from the declaration itself because the arithmetic
//! lives here: converting a touch position into a value, nudging an absolute
//! control by one step, and moving the copy an open edit holds.

use alloc::boxed::Box;

use crate::geometry::{Point, Rect};
use crate::host::{Theme, ThemeMetric};
use crate::screen::Rules;

/// What an interaction produces when it fires.
///
/// [`Trigger::Message`] covers buttons, rows and toggles: the widget knows what
/// it means, so it builds the message when the tree is built. A value control,
/// built with [`Trigger::value`] or [`Trigger::step`], is for controls whose
/// message depends on *where* the touch landed or how far the keys moved it —
/// the framework converts the position and calls the constructor, so no screen
/// re-derives slider geometry.
///
/// The engine's: without the `engine` feature an app cannot name it, and
/// its controls say what they send through their own constructors.
///
#[cfg_attr(not(feature = "engine"), doc = "```compile_fail,E0412")]
#[cfg_attr(feature = "engine", doc = "```ignore")]
/// let _: Option<xpui::Trigger<()>> = None;
/// ```
pub enum Trigger<M> {
    /// A message the widget built when the tree was built.
    Message(M),
    /// A value control: a slider, a stepper. Built with [`Trigger::value`] or
    /// [`Trigger::step`].
    Adjust(Box<Adjust<M>>),
    /// A message built from where the touch landed, measured from the
    /// control's top-left corner.
    ///
    /// For a control that is many targets in one rectangle — a board of cells,
    /// a keyboard — where an interaction per target would cost far more than
    /// the arithmetic that tells them apart. Confirm would reach it at its
    /// centre, so declare it without [`InputMask::FOCUS`](crate::InputMask::FOCUS)
    /// and let the screen's keys move a cursor instead.
    Located(Box<dyn Fn(Point) -> M>),
    /// The Back key, without a message: the runtime finishes the screen, or
    /// dismisses the dialog that is up, exactly as for the key.
    ///
    /// What a [`BackButton`](crate::BackButton) declares, so a screen that
    /// only wants "go back" needs no message for it.
    Back,
}

/// A value control's trigger: what it reads, its range, and the messages that
/// move it.
///
/// Built by [`Trigger::value`] and [`Trigger::step`]. It also carries the
/// rules a value control is driven by: converting a touch, and the edit an
/// open control takes the keys for. Only those constructors name the rules,
/// so an app with no value control links none of that code.
pub struct Adjust<M> {
    /// Builds the message from the resolved value, or from the delta.
    make: Make<M>,
    /// The message that sets a relative control outright, when it has one.
    set: Option<Make<M>>,
    /// The top of the control's range; the bottom is 0.
    max: i32,
    /// What the control reads right now.
    value: i32,
    /// Whether `make` takes a delta rather than a value.
    relative: bool,
    /// How a touch resolves, and how an open edit takes the keys.
    pub(crate) rules: Rules<M>,
}

/// What a value control reads, and the top of its range.
///
/// Named at the call, so the two numbers cannot trade places unseen.
///
/// ```
/// use xpui::{Reading, Slider};
/// # #[derive(Clone)] enum Msg { Set(i32) }
/// let volume = Slider::new(Reading { value: 40, max: 100 }).on_change(Msg::Set);
/// # let _ = volume;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// What the control reads right now.
    pub value: i32,
    /// The top of the control's range; the bottom is 0.
    pub max: i32,
}

/// A message constructor: a function pointer, or a closure for a control seen
/// through [`Modifiers::map`](crate::Modifiers::map), since composing two
/// function pointers is not a function pointer.
enum Make<M> {
    Plain(fn(i32) -> M),
    Mapped(Box<dyn Fn(i32) -> M>),
}

impl<M: 'static> Make<M> {
    fn map<P: 'static>(self, convert: impl Fn(M) -> P + Copy + 'static) -> Make<P> {
        Make::Mapped(Box::new(move |value| convert(self.call(value))))
    }
}

impl<M> Make<M> {
    fn call(&self, value: i32) -> M {
        match self {
            Make::Plain(make) => make(value),
            Make::Mapped(make) => make(value),
        }
    }
}

impl<M: 'static> Adjust<M> {
    /// This control with its messages translated, for
    /// [`Modifiers::map`](crate::Modifiers::map): one small allocation per
    /// touch frame, only for components that wrap a value control.
    pub(crate) fn map<P: 'static>(self, convert: impl Fn(M) -> P + Copy + 'static) -> Adjust<P> {
        Adjust {
            make: self.make.map(convert),
            set: self.set.map(|set| set.map(convert)),
            max: self.max,
            value: self.value,
            relative: self.relative,
            rules: Rules::new(),
        }
    }
}

impl<M> Adjust<M> {
    /// The message for a touch at `touch_x` on `track`: the value there for an
    /// absolute control, a step of nothing for a relative one.
    pub(crate) fn touched(&self, track: Rect, touch_x: i32) -> M {
        match self.relative {
            true => self.make.call(0),
            false => self.make.call(value_at(track, touch_x, self.max)),
        }
    }

    /// The message for Left or Right, `delta` one way or the other: see
    /// [`Trigger::resolve_step`].
    pub(crate) fn step(&self, delta: i32) -> M {
        match self.relative {
            true => self.make.call(delta),
            false => self
                .make
                .call(clamped(self.value.saturating_add(delta), self.max)),
        }
    }
}

impl<M> Trigger<M> {
    /// An absolute value control: a touch is converted into a value in
    /// `0..=reading.max`, and Left/Right resolve `value ± 1`.
    ///
    /// `make` builds the message from the value; `reading.value` is what the
    /// control reads right now, rebuilt with the tree every frame, so it is
    /// the screen's own reading.
    pub fn value(make: fn(i32) -> M, reading: Reading) -> Self {
        Trigger::Adjust(Box::new(Adjust {
            make: Make::Plain(make),
            set: None,
            max: reading.max,
            value: reading.value,
            relative: false,
            rules: Rules::new(),
        }))
    }

    /// A relative control: Left/Right, or a `-`/`+` glyph, send `-1` or `+1`
    /// through `make`, and the screen adds the delta to what it holds.
    ///
    /// `set` is the message that sets the control outright, and what makes it
    /// editable: a nudge cannot say "the value is this now", the one message an
    /// open edit commits. `reading.max` bounds the copy an open edit holds;
    /// `reading.value` is what the control reads right now, which an edit
    /// opens on.
    pub fn step(make: fn(i32) -> M, set: Option<fn(i32) -> M>, reading: Reading) -> Self {
        Trigger::Adjust(Box::new(Adjust {
            make: Make::Plain(make),
            set: set.map(Make::Plain),
            max: reading.max,
            value: reading.value,
            relative: true,
            rules: Rules::new(),
        }))
    }

    /// The message for a relative nudge, or `None` for a control that has no
    /// meaningful step.
    ///
    /// An absolute control is nudged by resolving `value + delta` against its
    /// own bounds, so Left and Right drive a `Slider` and a `Stepper` the same
    /// way from a screen's point of view. Clamped here rather than left to the
    /// screen: a screen that clamps is common, one that wraps or rejects is
    /// not, and the framework must not need to know which it got.
    pub fn resolve_step(&self, delta: i32) -> Option<M> {
        let Trigger::Adjust(adjust) = self else {
            return None;
        };
        Some((adjust.rules.stepped)(adjust, delta))
    }

    /// What the control reads now, for an editor to open on.
    ///
    /// Read once, on the frame an edit opens, to seed the copy the framework
    /// then owns. Cancel needs nothing from it: the screen's value never moved.
    ///
    /// `None` for a control with no reading at all — a row, a button — which is
    /// also every control an edit can never open on.
    pub fn current_value(&self) -> Option<i32> {
        match self {
            Trigger::Adjust(adjust) => Some(adjust.value),
            _ => None,
        }
    }

    /// The message that sets this control to `value` outright, or `None` for
    /// one that can only be nudged.
    ///
    /// Absolute by construction. A relative control has one only if it was
    /// given one — see [`Trigger::step`].
    pub fn set_to(&self, value: i32) -> Option<M> {
        let Trigger::Adjust(adjust) = self else {
            return None;
        };
        match adjust.relative {
            true => adjust.set.as_ref().map(|set| set.call(value)),
            false => Some(adjust.make.call(value)),
        }
    }

    /// Whether an edit can open on this control at all.
    ///
    /// It needs a reading to open on and a way to be **set outright**, because
    /// that is what Confirm dispatches. A control that can only be nudged would
    /// give a person a mode they could enter and move and never commit, which
    /// is worse than not offering the mode.
    pub fn is_editable(&self) -> bool {
        // Absolute by construction: it can always be set to what it read.
        matches!(self, Trigger::Adjust(adjust) if !adjust.relative || adjust.set.is_some())
    }

    /// One step from `from`, held inside the control's own range.
    ///
    /// For a value the framework is holding, not one the screen owns: an open
    /// edit keeps its own copy and paints from it, so the arithmetic happens
    /// here rather than in the screen's `update`. A step is one unit of the
    /// control's range, including for a relative control, whose `make` a
    /// screen is free to scale — that scale is what a *nudge* is worth to a
    /// screen holding its own value; inside an edit the framework holds it.
    ///
    /// `None` for a control with no value at all. A `max` that is not
    /// positive answers `0`: the rest of the framework treats such a control
    /// as empty, and `i32::clamp` panics when its low bound exceeds its high.
    pub fn stepped(&self, from: i32, delta: i32) -> Option<i32> {
        match self {
            Trigger::Adjust(adjust) => Some(clamped(from.saturating_add(delta), adjust.max)),
            _ => None,
        }
    }
}

impl<M: Clone> Trigger<M> {
    /// Resolves to a message, or `None` for [`Trigger::Back`], which has none.
    ///
    /// `touch_x` is the touch position, ignored by controls that do not
    /// depend on it.
    ///
    /// Public so a test can assert what a control *would* send without driving
    /// the whole runtime.
    pub fn resolve(&self, rect: Rect, touch_x: i32) -> Option<M> {
        self.resolve_at(rect, Point::new(touch_x, rect.y() + rect.height() / 2))
    }

    /// Resolves to a message for a touch at `point`, in screen coordinates.
    ///
    /// [`resolve`](Self::resolve) for a control that also reads how far down
    /// the touch landed, which only [`Trigger::Located`] does.
    pub fn resolve_at(&self, rect: Rect, point: Point) -> Option<M> {
        Some(match self {
            Trigger::Back => return None,
            Trigger::Message(message) => message.clone(),
            Trigger::Located(make) => make(Point::new(point.x - rect.x(), point.y - rect.y())),
            // A nudge has no position to resolve, so a `Confirm` that reached
            // one would ask for a step of nothing. It does not:
            // `focused_message` declines anything carrying `ADJUST`, which is
            // every control that gets here.
            Trigger::Adjust(adjust) => (adjust.rules.touched)(&**adjust, rect, point.x),
        })
    }
}

/// `value` held inside `0..=max`, and `0` for a `max` that is not positive.
fn clamped(value: i32, max: i32) -> i32 {
    value.clamp(0, max.max(0))
}

/// The value a touch at `touch_x` represents within `track`, rounded to nearest.
///
/// The inset and knob width come from the theme rather than from constants
/// here: the host draws the knob, and a copy of its dimensions would keep
/// converting touches against the old geometry the day the theme changed it.
pub fn value_at(track: Rect, touch_x: i32, max: i32) -> i32 {
    let inset = Theme::metric(ThemeMetric::SliderSideInset);
    let knob = Theme::metric(ThemeMetric::SliderKnobWidth);

    let usable = (track.width() - inset * 2 - knob).max(1);
    let offset = (touch_x - track.x() - inset - knob / 2).clamp(0, usable);
    (offset * max + usable / 2) / usable
}
