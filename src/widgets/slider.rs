//! A value slider.

use crate::geometry::{Point, Size};
use crate::host::{ControlState, Theme, ThemeMetric};
use crate::layout::{Adjustable, Modifiers, Report};
use crate::view::{Either, Element, InputMask, Interactions, Node, Reading, Trigger, View};
use crate::vstack;
use crate::widgets::header_line::HeaderLine;
use crate::widgets::readout::Readout;
use alloc::string::String;

/// A horizontal slider showing `value` out of `max`.
///
/// Stateless by design: it draws the value it is given and never changes it.
/// The screen owns the value and adjusts it in
/// [`update`](crate::Screen::update).
///
/// ```rust
/// # use xpui::{Reading, Slider};
/// # xpui::testing::install();
/// # const MIN: i32 = 5;
/// # const MAX: i32 = 60;
/// # let minutes = 15;
/// # let _: Slider<()> =
/// Slider::new(Reading { value: minutes - MIN, max: MAX - MIN })
/// # ;
/// ```
///
/// Give it [`on_change`](Slider::on_change) and the framework converts a touch
/// into a value for you.
///
/// **It is also a focus stop**: Up and Down reach it, and Left and Right move
/// it one step against its own bounds, so a board with no touchscreen can still
/// change it. [`without_focus`](Slider::without_focus) gives that up, for a
/// track inside a larger control that owns the stop itself.
pub struct Slider<M> {
    value: i32,
    max: i32,
    /// Built when a drag or tap lands on the track; `None` leaves the slider
    /// display-only.
    make: Option<fn(i32) -> M>,
    /// Set when this slider is the track of a larger control, which then owns
    /// the focus stop. See [`Slider::without_focus`].
    embedded: bool,
    /// The unit shown after the number, when this slider draws one at all.
    /// `Some("")` is a bare number; `None` is no readout.
    readout: Option<&'static str>,
    /// The name on the header line, when this slider carries its own.
    title: Option<String>,
}

impl<M> Slider<M> {
    /// A slider at `reading.value` of `reading.max`.
    ///
    /// A `max` of zero or less draws no track rather than dividing by zero; a
    /// title and a readout still draw.
    pub fn new(reading: Reading) -> Self {
        Slider {
            value: reading.value,
            max: reading.max,
            make: None,
            embedded: false,
            readout: None,
            title: None,
        }
    }

    /// A slider at `percent` of the way along.
    pub fn percent(percent: i32) -> Self {
        Slider::new(Reading {
            value: percent.clamp(0, 100),
            max: 100,
        })
    }

    /// Reports drags, taps and key nudges by building a message from the new
    /// value.
    ///
    /// The framework converts the touch position, so the screen never sees
    /// geometry:
    ///
    /// ```rust
    /// # use xpui::{Reading, Slider};
    /// # #[derive(Clone, Copy)]
    /// # enum Msg { Brightness(i32) }
    /// # xpui::testing::install();
    /// # let brightness = 40;
    /// Slider::new(Reading { value: brightness, max: 100 }).on_change(Msg::Brightness);
    /// ```
    pub fn on_change(mut self, make: fn(i32) -> M) -> Self {
        self.make = Some(make);
        self
    }

    /// Draws the value as a number on a line above the track, at its trailing
    /// edge — beside [`title`](Slider::title) when there is one.
    ///
    /// **This is the only thing that shows the value while an edit is open.**
    /// The framework holds the value then and the screen is not told it, so a
    /// number a screen painted beside the control stands still while the knob
    /// moves; this one is drawn from the working copy.
    ///
    /// `suffix` is appended as given: `"%"`, `"px"`, or `""` for a bare number.
    /// `&'static` because it is copied into a fixed buffer beside the digits.
    ///
    /// ```rust
    /// # use xpui::{Reading, Slider};
    /// # #[derive(Clone, Copy)]
    /// # enum Msg { Warmth(i32) }
    /// # xpui::testing::install();
    /// # let warmth = 25;
    /// Slider::new(Reading { value: warmth, max: 100 }).on_change(Msg::Warmth).readout("%");
    /// ```
    pub fn readout(mut self, suffix: &'static str) -> Self {
        self.readout = Some(suffix);
        self
    }

    /// Names the control on the same line as its number.
    ///
    /// The value on that line has to be the control's, or it stands still
    /// while an edit moves the track — so the line is the control's too.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Drops this slider's focus stop, for a track inside a larger control that
    /// owns the stop itself — and with it, being nudged by key.
    ///
    /// A [`Stepper`](crate::Stepper) is **one** focus stop and three touch
    /// targets: its two glyphs and the track it wraps. Without this the track
    /// would be a second stop and Up/Down would stop twice on one row. Touch
    /// is unaffected: an embedded track still drags and takes a tap.
    pub fn without_focus(mut self) -> Self {
        self.embedded = true;
        self
    }
}

impl<M: 'static> View for Slider<M> {
    type Message = M;

    /// The header line over the host-drawn track, as one stop the keys
    /// adjust unless a larger control owns it.
    fn body(self) -> impl Element<M> {
        let reading = Reading {
            value: self.value,
            max: self.max,
        };
        let title = self.title.as_deref().unwrap_or("");
        let report = Report::new("slider", title);
        // A slider nothing can change reads the screen's value, idle,
        // whatever holds the keys around it.
        let report = match self.make {
            Some(_) => report.value(reading.value, reading.max).control_state(),
            None => report
                .state("value", Readout::new(reading.value, "").as_str())
                .state("max", Readout::new(reading.max, "").as_str())
                .state("state", "idle"),
        };
        let header = HeaderLine::new(self.title, self.readout, reading);
        let control = vstack![0; header, Track::new(reading, self.make)];
        // **Two rects, because a focus stop is not a touch target.** The
        // stop covers the header too, so scrolling to it shows the name and
        // number; touch stays on the track, where a finger sets a value.
        match (self.make, self.embedded) {
            (Some(_), true) => Either::First(control),
            (Some(make), false) => {
                Either::Second(Adjustable::new(Element::lower(control), make, reading))
            }
            (None, _) => Either::Second(Adjustable::inert(Element::lower(control))),
        }
        .report(report)
    }
}

/// The track, drawn by the host: one themed row tall, as wide as it is
/// offered, taking drags and taps when the slider has a message to send.
struct Track<M> {
    reading: Reading,
    make: Option<fn(i32) -> M>,
    /// What the keys will do to it next, learned during the interactions
    /// walk and read back by `render`.
    state: ControlState,
    measured: Size,
}

impl<M> Track<M> {
    fn new(reading: Reading, make: Option<fn(i32) -> M>) -> Self {
        Track {
            reading,
            make,
            state: ControlState::Idle,
            measured: Size::ZERO,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Track<M> {}
impl<M> Node<M> for Track<M> {
    fn measure(&mut self, available: Size) {
        // One themed row tall, so a slider lines up with list rows beside it —
        // but never shorter than the knob the host will draw.
        let row = Theme::metric(ThemeMetric::ListRowHeight)
            .max(Theme::metric(ThemeMetric::SliderKnobHeight));
        self.measured = Size::new(available.width, row);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let Some(make) = self.make else { return };
        // DRAG so held frames come here and nowhere else, TAP so a jab on the
        // track jumps to that value. **Used for the touch region as well as
        // the paint**: a drag is converted against this rect, so a track
        // drawn anywhere else would put the knob where the finger was not.
        let trigger = Trigger::value(make, self.reading);
        out.declare(
            self.bounds(origin),
            InputMask::TAP.union(InputMask::DRAG),
            trigger,
        );
        // The stop is the slider's, or the larger control's it is part of.
        let holds_focus = out.parent_focused();
        // An open edit holds the value; the screen's has not moved and will
        // not until Confirm, so the knob paints from the edit's copy. Safe
        // after declaring: there is one focus, so a control that holds it
        // while an edit is open is the one the edit is on.
        if holds_focus && let Some(value) = out.editing_value() {
            self.reading.value = value;
        }
        self.state = match (holds_focus, out.is_editing()) {
            (true, true) => ControlState::Editing,
            (true, false) => ControlState::Focused,
            (false, _) => ControlState::Idle,
        };
    }

    fn render(&self, origin: Point) {
        // The host draws the track, the fill and the knob. It already owns that
        // geometry for its own screens, and deriving it again here is how the
        // two drift apart.
        if self.measured.is_empty() || self.reading.max <= 0 {
            return;
        }
        let Reading { value, max } = self.reading;
        Theme::draw_slider(self.bounds(origin), value, max, self.state);
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Track<M> {}
impl<M> Element<M> for Track<M> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
