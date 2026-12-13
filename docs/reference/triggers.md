# Triggers

What an interaction produces when it fires. A widget says what kind of thing it
is as it declares a region, and every frame the runtime turns input into the
screen's own message: one the widget built with the tree, or one built from a
value where a touch landed or a step the keys asked for.

[Interactions](interactions.md) is how a widget declares the regions a trigger
belongs to. [Controls](controls.md) is how a slider uses these, and
[Steppers](steppers.md) how a stepper does. This page is what each piece does.

## Topics

| | |
|---|---|
| [`testing::Trigger`](#testingtrigger) | What an interaction produces when it fires. |
| [`testing::Adjust`](#testingadjust) | A value control's trigger: what it reads, its range, and the messages that move it. |
| [`Reading`](#reading) | What a value control reads, and the top of its range. |
| [`testing::value_at`](#testingvalue_at) | The value a touch at `touch_x` represents within `track`, rounded to nearest. |

## `testing::Trigger`

What an interaction produces when it fires.

```text
pub enum Trigger<M>
```

A widget says what kind of thing it is, and the runtime turns one frame of
input into the screen's own message. `Message` covers buttons, rows and
toggles: the widget knows what it means, so it builds the message when the tree
is built. A value control, built with [`testing::Trigger::value`](#testingtriggervalue) or
[`testing::Trigger::step`](#testingtriggerstep), is for controls whose message depends on
**where** the touch landed or how far the keys moved it: the framework converts
the position and calls the constructor, so no screen re-derives slider
geometry. For anything continuous, never send one message per pixel.

| Variant | Meaning |
|---|---|
| `testing::Trigger::Message` | A message the widget built when the tree was built. |
| `testing::Trigger::Adjust` | A value control: a slider, a stepper. Built with `Trigger::value` or `Trigger::step`. |
| `testing::Trigger::Located` | A message built from where the touch landed, measured from the control's top-left corner. |
| `testing::Trigger::Back` | The Back key, without a message: the runtime finishes the screen, or dismisses the dialog that is up, exactly as for the key. |

A value control is absolute (`Trigger::value`: a touch sets a value) or
relative (`Trigger::step`: the keys send a delta). Both are built from these
parameters, kept in the private [`testing::Adjust`](#testingadjust) the variant carries:

| Parameter | Meaning |
|---|---|
| `make` | Builds the message from the resolved value, or from the delta. |
| `reading.max` | The top of the control's range. The bottom is always 0. |
| `reading.value` | What the control reads right now, rebuilt with the tree every frame. |
| `set` | A relative control's message that sets it outright, when it has one. |

The two numbers come as one [`Reading`](#reading), whose fields are named at
the call, so a value and a range cannot trade places unseen.

**`value` is what the control reads right now.** An absolute control needs it to
be nudged, since one step of an absolute value is `value + delta`; without it,
Left and Right could focus a control and still not change it. A relative
control needs it for an edit to open on.

**`set` is what makes a relative control editable.** A nudge is worth whatever
the screen decides, so it cannot express "the value is this now", the one
message an open edit commits. A relative control without a setter can be
nudged but never opened.

**`max` bounds the value while the framework holds it.** Outside an edit a
screen clamps; inside one the framework owns the copy, and an unbounded copy
would commit a number the screen never showed.

### Many targets in one rectangle

`Located` is for a control that is many targets in one rectangle, such as a
board of cells or a keyboard, where an interaction per target would cost far
more than the arithmetic that tells them apart. It is boxed, since it captures
the layout it divides; [`CellGrid`](boards.md#cellgrid) is the one in xpui.
Confirm would reach it at its centre, so declare it without `InputMask::FOCUS`
and let the screen's keys move a cursor instead.

A relative control is distinct from an absolute one because the screen adds
the delta to whatever it currently holds, rather than being handed an absolute.
Composing two function pointers is not a function pointer, so a component that
wraps a value control, seen through [`Modifiers::map`](modifiers.md#modifiersmap),
costs one small allocation per touch frame.

**Example — what each kind sends**

```rust
use xpui::{Rect, Reading, testing};
use xpui::testing::Trigger;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Msg {
    Open,
    Set(i32),
    Nudge(i32),
}

testing::install();
let track = Rect::new(0, 0, 200, 40);

let row = Trigger::Message(Msg::Open);
assert_eq!(row.resolve(track, 120), Some(Msg::Open));
assert_eq!(row.resolve_step(1), None);

// Absolute: a touch becomes a value, and a nudge is held inside 0..=max.
let slider = Trigger::value(Msg::Set, Reading { value: 40, max: 100 });
assert_eq!(slider.resolve(track, 100), Some(Msg::Set(50)));
assert_eq!(slider.resolve_step(1), Some(Msg::Set(41)));
assert_eq!(slider.resolve_step(500), Some(Msg::Set(100)));

// Relative: the screen gets the delta and does the adding.
let stepper = Trigger::step(Msg::Nudge, Some(Msg::Set), Reading { value: 40, max: 100 });
assert_eq!(stepper.resolve_step(-1), Some(Msg::Nudge(-1)));
```

### Building a value control

#### `testing::Trigger::value`

An absolute value control: a touch is converted into a value in `0..=reading.max`, and Left/Right resolve `value ± 1`.

```text
pub fn value(make: fn(i32) -> M, reading: Reading) -> Self
```

| Parameter | Meaning |
|---|---|
| `make` | Builds the message from the value. |
| `reading` | What the control reads right now, and the top of its range (the bottom is 0). |

`reading.value` is rebuilt with the tree every frame, so it is the screen's own
reading. What a [`Slider`](controls.md#slider) declares, and a
[`Stepper`](steppers.md#stepper) given only `on_change`.

#### `testing::Trigger::step`

A relative control: Left/Right, or a `-`/`+` glyph, send `-1` or `+1` through `make`, and the screen adds the delta to what it holds.

```text
pub fn step(make: fn(i32) -> M, set: Option<fn(i32) -> M>, reading: Reading) -> Self
```

| Parameter | Meaning |
|---|---|
| `make` | Builds the message from the delta. |
| `set` | The message that sets the control outright, or `None`. |
| `reading` | What the control reads right now, which an edit opens on, and the top of the range an open edit holds the copy in. |

`set` is what makes it editable: a nudge cannot say "the value is this now",
the one message an open edit commits. What a `Stepper` given `on_step`
declares.

### Resolving input

#### `testing::Trigger::resolve`

Resolves to a message, or `None` for `Trigger::Back`, which has none.

```text
pub fn resolve(&self, rect: Rect, touch_x: i32) -> Option<M>
```

| Parameter | Meaning |
|---|---|
| `rect` | The region the interaction declared. |
| `touch_x` | The touch position, ignored by controls that do not depend on it. |

An absolute value control converts `touch_x` through [`testing::value_at`](#testingvalue_at). A
relative one resolves to `make(0)`, which Confirm never asks for, because it
declines anything carrying `InputMask::ADJUST`. Public so a test can assert what a
control would send without driving the whole runtime.

#### `testing::Trigger::resolve_at`

Resolves to a message for a touch at `point`, in screen coordinates.

```text
pub fn resolve_at(&self, rect: Rect, point: Point) -> Option<M>
```

[`resolve`](#testingtriggerresolve) for a control that also reads how far down the
touch landed, which only `Located` does: it is handed `point` measured from
the corner of `rect`. The runtime resolves every tap and long press this way;
`resolve(rect, x)` is `resolve_at` at the middle of the rectangle's height.

#### `testing::Trigger::resolve_step`

The message for a relative nudge, or `None` for a control that has no meaningful step.

```text
pub fn resolve_step(&self, delta: i32) -> Option<M>
```

An absolute control is nudged by resolving `value + delta` against its own
bounds, so Left and Right drive a `Slider` and a `Stepper` the same way from a
screen's point of view. It is clamped here rather than left to the screen: a
screen that clamps is common, one that wraps or rejects is not, and the
framework must not need to know which it got.

### Editing a value

#### `testing::Trigger::current_value`

What the control reads now, for an editor to open on.

```text
pub fn current_value(&self) -> Option<i32>
```

Read once, on the frame an edit opens, to seed the copy the framework then
owns. `None` for a control with no reading, a row or a button, which is also
every control an edit can never open on.

#### `testing::Trigger::is_editable`

Whether an edit can open on this control at all.

```text
pub fn is_editable(&self) -> bool
```

It needs a reading to open on and a way to be **set outright**, because that is
what Confirm dispatches. An absolute value control always is; a relative one is
when it has `set`; a `Message` never is.

#### `testing::Trigger::stepped`

One step from `from`, held inside the control's own range.

```text
pub fn stepped(&self, from: i32, delta: i32) -> Option<i32>
```

| Parameter | Meaning |
|---|---|
| `from` | The edit's working copy. |
| `delta` | `-1` or `+1`. |

For a value the framework is holding, not one the screen owns. A step is one
unit of the range, including for a relative control whose `make` the screen
scales: that
scale is what a nudge is worth to a screen, and inside an edit the framework
holds the value. `None` for a `Message`; a `max` that is not positive answers
`0`.

#### `testing::Trigger::set_to`

The message that sets this control to `value` outright, or `None` for one that can only be nudged.

```text
pub fn set_to(&self, value: i32) -> Option<M>
```

What Confirm sends when it closes an edit. Absolute controls always have one;
a relative control has one only if it was given `set`.

**Example — an edit on a stepper, and one that cannot open**

```rust
use xpui::Reading;
use xpui::testing::Trigger;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Msg {
    Set(i32),
    Nudge(i32),
}

let near_the_top = Reading { value: 98, max: 100 };
let editable = Trigger::step(Msg::Nudge, Some(Msg::Set), near_the_top);
assert!(editable.is_editable());
let start = editable.current_value().unwrap();
let moved = editable.stepped(start, 1).and_then(|value| editable.stepped(value, 1));
let moved = moved.and_then(|value| editable.stepped(value, 1));
assert_eq!(moved, Some(100), "held inside 0..=max");
assert_eq!(editable.set_to(100), Some(Msg::Set(100)));

let nudge_only = Trigger::step(Msg::Nudge, None, near_the_top);
assert!(!nudge_only.is_editable());
assert_eq!(nudge_only.set_to(100), None);
```

**See also:** [`testing::value_at`](#testingvalue_at), [`testing::Interactions::declare`](interactions.md#testinginteractionsdeclare),
[reporting a value](../writing-a-widget.md#reporting-a-value)

## `testing::Adjust`

A value control's trigger: what it reads, its range, and the messages that move it.

```text
pub struct Adjust<M>
```

What `Trigger::Adjust` carries. Its fields are private: build one with
[`testing::Trigger::value`](#testingtriggervalue) or [`testing::Trigger::step`](#testingtriggerstep), and read
it through `Trigger`'s methods.

It also carries the rules a value control is driven by: converting a touch,
and the edit an open control takes the keys for. Only those two constructors
name the rules, so an app with no value control links none of that code: about
800 bytes of every dessen app that has no slider or stepper.

**See also:** [`testing::Trigger`](#testingtrigger), [`Reading`](#reading), [`Slider`](controls.md#slider),
[`Stepper`](steppers.md#stepper)

## `Reading`

What a value control reads, and the top of its range.

```text
pub struct Reading
```

| Field or constant | Abstract |
|---|---|
| `Reading::value` | What the control reads right now. |
| `Reading::max` | The top of the control's range; the bottom is 0. |

What [`testing::Trigger::value`](#testingtriggervalue) and [`testing::Trigger::step`](#testingtriggerstep)
take, rather than two numbers in a row: the fields are named where the trigger
is built, so a value and a range cannot trade places unseen. `Copy`, and two
registers wide, so it costs nothing over the two numbers.

**See also:** [`testing::Trigger`](#testingtrigger), [`testing::Adjust`](#testingadjust)

## `testing::value_at`

The value a touch at `touch_x` represents within `track`, rounded to nearest.

```text
pub fn value_at(track: Rect, touch_x: i32, max: i32) -> i32
```

| Parameter | Meaning |
|---|---|
| `track` | The track's region, in screen pixels. |
| `touch_x` | The touch position, in the same coordinates. |
| `max` | The top of the range; the result is always in `0..=max`. |

The usable length is the track's width less the theme's side inset at each end
and one knob width, since the knob's centre is what a finger places. A touch
outside it clamps to the nearer end. The inset and knob width come from the
theme, through `ThemeMetric::SliderSideInset` and
`ThemeMetric::SliderKnobWidth`, rather than from constants: the host draws the
knob, and a copy of its dimensions would convert touches against the old
geometry the day the theme changed it.

A widget rarely calls this: an absolute value control does, inside
[`testing::Trigger::resolve`](#testingtriggerresolve). Call it directly for a control of your own
whose track is drawn by the same theme.

**Example — converting a touch under the fake host**

```rust
use xpui::{Rect, testing};
use xpui::testing::value_at;

testing::install();
let track = Rect::new(0, 0, 200, 40);
// 200 less two insets of 8 and a knob of 14 leaves 170 usable pixels,
// starting 15 pixels in.
let start = testing::SLIDER_SIDE_INSET + testing::SLIDER_KNOB_WIDTH / 2;
assert_eq!(start, 15);

assert_eq!(value_at(track, 0, 100), 0); // before the track clamps
assert_eq!(value_at(track, start, 100), 0);
assert_eq!(value_at(track, 100, 100), 50);
assert_eq!(value_at(track, 185, 100), 100);
assert_eq!(value_at(track, 480, 100), 100); // past the end clamps
```

**See also:** [`testing::Trigger::value`](#testingtriggervalue), [`Slider`](controls.md#slider)
