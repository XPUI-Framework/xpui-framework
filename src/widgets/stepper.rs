//! A slider flanked by `-` and `+` steps.

use crate::host::{Theme, ThemeMetric};
use crate::layout::{Adjustable, Alignment, Description, HStack, Modifiers, NATURAL, tap_only};
use crate::view::engine::Seal;
use crate::view::{Reading, View};
use crate::vstack;
use crate::widgets::header_line::HeaderLine;
use crate::widgets::{Slider, Text};
use alloc::borrow::Cow;

/// The row every adjustable setting uses: fine steps at each end, a draggable
/// track between them.
///
/// The glyphs are framed to a row-height square so they sit where the eye
/// expects, and the framework widens anything smaller to the theme's minimum
/// touch target — so a one-character `-` is still comfortably hittable.
///
/// ```rust
/// # use xpui::Stepper;
/// # #[derive(Clone, Copy)]
/// # enum Msg { Brightness(i32), BrightnessStep(i32) }
/// # xpui::testing::install();
/// # let brightness = 40;
/// Stepper::new(brightness)
///     .on_change(Msg::Brightness)    // dragged or tapped on the track
///     .on_step(Msg::BrightnessStep); // -1 or +1 from the end glyphs
/// ```
pub struct Stepper<'a, M> {
    value: i32,
    max: i32,
    change: Option<fn(i32) -> M>,
    step: Option<fn(i32) -> M>,
    /// The unit shown after the number, when this stepper draws one at all.
    readout: Option<&'static str>,
    /// The name on the header line, when this stepper carries its own.
    title: Option<Cow<'a, str>>,
}

impl<'a, M: Clone + 'static> Stepper<'a, M> {
    /// A stepper over 0..=100.
    pub fn new(value: i32) -> Self {
        Stepper::ranged(Reading { value, max: 100 })
    }

    /// A stepper at `reading.value`, over 0..=`reading.max`.
    pub fn ranged(reading: Reading) -> Self {
        Stepper {
            value: reading.value,
            max: reading.max,
            change: None,
            step: None,
            readout: None,
            title: None,
        }
    }

    /// Draws the value as a number on the line above the row, at its trailing
    /// edge — beside [`title`](Stepper::title) when there is one.
    ///
    /// **This is the only thing that shows the value while an edit is open.**
    /// The framework holds the value then and the screen is not told it, so a
    /// number a screen painted beside the control stands still while the track
    /// moves. See [`Slider::readout`](crate::Slider::readout).
    pub fn readout(mut self, suffix: &'static str) -> Self {
        self.readout = Some(suffix);
        self
    }

    /// Names the control on the same line as its number.
    ///
    /// See [`Slider::title`](crate::Slider::title).
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sends `make(new_value)` when the track is dragged or tapped.
    ///
    /// It is also what an open edit commits, so a stepper without it can be
    /// nudged but never opened. Given no [`on_step`](Stepper::on_step), it
    /// drives the glyphs and the Left/Right keys as well, with the value one
    /// step either side, held inside the range.
    pub fn on_change(mut self, make: fn(i32) -> M) -> Self {
        self.change = Some(make);
        self
    }

    /// Sends `make(-1)` or `make(+1)` from the end glyphs and the Left/Right
    /// keys.
    ///
    /// Optional: for a screen that wants a relative nudge, whatever a step is
    /// worth to it. Without it, the glyphs and the keys send
    /// [`on_change`](Stepper::on_change) one step from the current value.
    pub fn on_step(mut self, make: fn(i32) -> M) -> Self {
        self.step = Some(make);
        self
    }

    /// The glyph row: `-`, the track, `+`, with the theme's live metrics.
    fn row(&self) -> HStack<'static, M> {
        let row_height = Theme::metric(ThemeMetric::ListRowHeight);
        let gap = Theme::metric(ThemeMetric::VerticalSpacing);

        let mut slider = Slider::new(Reading {
            value: self.value,
            max: self.max,
        })
        .without_focus();
        if let Some(make) = self.change {
            slider = slider.on_change(make);
        }

        let square = NATURAL.width(row_height).height(row_height);
        let mut stack = HStack::new(gap);
        if let Some(minus) = self.nudge(-1) {
            // `Text` is a `View<M>` for every `M`, so the message type has to
            // be named before the modifier chain can resolve.
            // A tap target on every board: the row as a whole is the one
            // focus stop, and Left and Right do what the glyphs do, so the
            // keys never land on a bare glyph.
            stack = stack.push(tap_only(
                Modifiers::<M>::frame(Text::new("-"), square),
                minus,
            ));
        }
        stack = stack.push(slider.flexible());
        if let Some(plus) = self.nudge(1) {
            stack = stack.push(tap_only(
                Modifiers::<M>::frame(Text::new("+"), square),
                plus,
            ));
        }

        stack.align(Alignment::Center)
    }
}

impl<'a, M: Clone + 'static> Stepper<'a, M> {
    /// What a glyph `delta` steps away sends: the nudge when there is one,
    /// otherwise the value that far along, held inside the range.
    fn nudge(&self, delta: i32) -> Option<M> {
        match (self.step, self.change) {
            (Some(step), _) => Some(step(delta)),
            (None, Some(change)) => Some(change(
                self.value.saturating_add(delta).clamp(0, self.max.max(0)),
            )),
            (None, None) => None,
        }
    }

    /// Where the control stands, out of its range.
    fn reading(&self) -> Reading {
        Reading {
            value: self.value,
            max: self.max,
        }
    }
}

impl<M: Clone + 'static> View<M> for Stepper<'_, M> {
    /// The header line over the glyph row, as **one** focus stop that Left
    /// and Right adjust. Without it a stepper would be three stops (minus,
    /// track, plus) and Up/Down would walk through glyphs instead of between
    /// settings.
    fn body(self) -> impl View<M> {
        let reading = self.reading();
        let report = Description::new("stepper", self.title.as_deref().unwrap_or(""))
            .value(reading.value, reading.max);
        let row = self.row();
        let header = HeaderLine::new(self.title, self.readout, reading);
        let control = View::lower(vstack![0; header, row], Seal);
        // Relative when the screen asked for nudges, with the track's own
        // setter so an open edit can commit an absolute value; absolute
        // otherwise; and no stop when nothing could change it.
        match (self.step, self.change) {
            (Some(step), set) => Adjustable::stepped(control, step, set, reading),
            (None, Some(make)) => Adjustable::new(control, make, reading),
            (None, None) => Adjustable::inert(control),
        }
        .describe(report)
    }
}
