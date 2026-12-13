# Writing a widget

This is for XPUI itself. An application writes components, each a
[`View`](../src/view/mod.rs) with a `body`:
[writing a component](writing-a-component.md) is that guide. A widget here
is a primitive: a node that draws through the renderer or places its
children by geometry. Outside the crate the node cannot be named, so every
example below compiles only with the `engine` feature. What a node declares,
`Interactions` and the `Trigger` each entry fires, is the engine's too: at
the crate root with `engine`, and in `xpui::testing`, where the examples
import them from, for tests. There are three required methods and a few
optional ones with sensible defaults.

## The three you must write

```rust
# #[cfg(feature = "engine")] {
# use xpui::{Point, Rect, Renderer, Size, View};
# use xpui::testing::Node;
# #[derive(Default)]
# struct Underline { measured: Size }
impl<M> Node<M> for Underline {
    fn measure(&mut self, available: Size) {
        // How big do you want to be, given this much room?
        self.measured = Size::new(available.width, 2);
    }

    fn size(&self) -> Size {
        // What you decided last time you were measured.
        self.measured
    }

    fn render(&self, origin: Point) {
        // Paint yourself with your top-left corner here.
        Renderer::fill_rect(Rect { origin, size: self.measured }, true);
    }
}
# }
```

`measure` and `size` are separate because a parent needs to ask twice: once to
find out what you want, then again after it has decided where you go.

**Never measure text by guessing.** Ask the backend:

```rust
# use xpui::Font;
# xpui::testing::install();
# struct Label { content: String, font: Font }
# impl Label {
#     fn width(&self) -> i32 {
#         let font = self.font;
let width = font.text_width(&self.content);
#         width
#     }
# }
```

Estimating character widths is what used to push content off the bottom of the
screen.

## Responding to touch

Add `interactions` and declare a rectangle:

```rust
# #[cfg(feature = "engine")] {
# use xpui::{InputMask, Point, Rect, Size, View};
# use xpui::testing::{Interactions, Trigger};
# use xpui::testing::Node;
# struct Underline<M> { measured: Size, message: Option<M> }
# impl<M: Clone> Node<M> for Underline<M> {
#     fn measure(&mut self, available: Size) { self.measured = Size::new(available.width, 2); }
#     fn size(&self) -> Size { self.measured }
#     fn render(&self, _origin: Point) {}
fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
    let Some(message) = self.message.clone() else { return };
    out.declare(
        Rect { origin, size: self.size() },
        InputMask::TAP,
        Trigger::Message(message),
    );
}
# }
# }
```

The mask is the important choice:

| Mask | Means |
|---|---|
| `TAP` | A completed tap. Held frames never arrive. |
| `DRAG` | Every frame while a finger is down — sliders want this. |
| `FOCUS` | Joins the Up/Down focus order for hardware buttons. |
| `LONG_PRESS` | A finger held for 500 ms: fires once, and its release fires nothing. |
| `ADJUST` | Moved one step at a time by Left/Right rather than fired by Confirm. What a value control declares. |
| `DEFAULT` | `TAP` plus `FOCUS`: what most controls want. |

**The rect you declare with `FOCUS` is also what gets scrolled into view.** The
runtime scrolls the least that brings it there, so a control that declares only
its *moving part* — a track, without the line above it naming the value —
settles with that part at the top of the viewport and everything above it
clipped off the panel. On a short screen the name and the reading disappear
exactly when the keys arrive on them. Declare the whole control for `FOCUS`, and
a second, smaller rect for `TAP`/`DRAG` if a finger should only land on part of
it. `Slider` does both; it did not always, which is how this is known.

If your control is small, you do not need to grow it for fingers — `Tappable`
already widens an undersized hit area to the theme's minimum, over room no
other control drew in. Wrap it rather than duplicating that logic.

## Reporting a value

For anything continuous, do not send one message per pixel. Declare a `Trigger`
that carries the arithmetic instead:

```rust
# use xpui::Reading;
# use xpui::testing::Trigger;
# #[derive(Clone, Copy)]
# enum Msg { Set(i32), Nudge(i32) }
let reading = Reading { value: 40, max: 100 };
# let _: [Trigger<Msg>; 2] = [
// absolute, from a position
Trigger::value(Msg::Set, reading),
// relative, -1 / +1
Trigger::step(Msg::Nudge, Some(Msg::Set), reading),
# ];
```

The runtime turns a touch position into a value and calls `make`. This is how
`Slider` and `Stepper` work.

**`value` is what the control reads right now**, and both kinds carry it. An
absolute control needs it to be *nudged* — one step of an absolute value is
`value + delta`, and without it Left and Right could focus a control and still
not change it.

**`set` on a relative control is what makes it editable.** A nudge is worth
whatever the screen decides — a frontlight row reads one as five units — so a
nudge cannot express "this is the number now". An open edit has to: the
framework holds the value while the keys move it and dispatches once, at
Confirm, with an absolute. A control without a setter can still be nudged but
never opens an edit.

**`max` bounds the value while the framework holds it.** Outside an edit a
relative control never needs one — the screen adds the delta to whatever it has
and clamps however it likes. Inside one the framework owns the number, and a
working copy nothing bounds runs off the end of the track and commits something
the panel never showed.

## The optional methods

- `stacking()` — how your view takes part in a stack's layout: a
  `Stacking`, `Stacking::FIXED` unless you say otherwise. Its `flexible` is
  `true` to absorb leftover space along the stacking axis, as `Spacer` and
  `Flexible` do; its `counts_across` is `false` if your measured size should
  not make the parent grow *across* the axis. Only `Spacer` says no, and the
  reason is written down at the type: a spacer records the full extent it was
  offered, so counting it made rows as tall as the screen.

Most widgets need neither. The trait has hidden methods as well
(`into_box`, `into_children`, `take_many`): XPUI's own choosing and
spreading nodes use them, an `Either` or `Option` boxing only the branch it
chose. Their defaults are right for any node you write; leave them.

## Compose before you implement

A primitive only draws through the renderer or places children by geometry;
everything else is a `View` with a body. Most widgets are arrangements of
existing ones: [`Toggle`](../src/widgets/toggle.rs) is a `ListRow`, and
[`Button`](../src/widgets/controls/push_button.rs) is text, a background
and a tap. Write a node only when nothing composed can draw it.

Composing keeps your widget in step with the modifiers round it, which a
node of your own does not see:

- **`.line_width(width)`** reaches lines that set no width: a
  [`Path`](reference/shapes.md#path) with no `.stroke`, a bar button's glyph.
  A line your node draws through the renderer is as wide as it says.
- **`.border(width)`** restyles the outline at a view's bounds: a
  `background` drawn with `Paint::Stroke`, a group box's, a badge's. XPUI's
  stacks, paddings and frames end its reach; a node of yours does not, so a
  `.border` round it is taken by the first such outline among its children,
  wherever the node places that child. Wrap a moved child in a `.padding` or
  a `.frame` to end the reach there.
- **A [`Divider`](reference/lists.md#divider)** runs across or down by the
  nearest stack, and takes its thickness from the nearest frame. A node that
  measures a divider itself passes on what the stack and frame round the node
  said: put the divider in a stack of its own to choose.

## Testing it

Install the fake host and assert on geometry — no hardware, no simulator:

```rust
# #[cfg(feature = "engine")] {
# use xpui::{Point, Size, View};
# use xpui::testing::Node;
# #[derive(Default)]
# struct Underline { measured: Size }
# impl Underline { fn new() -> Self { Underline::default() } }
# impl<M> Node<M> for Underline {
#     fn measure(&mut self, available: Size) { self.measured = Size::new(available.width, 2); }
#     fn size(&self) -> Size { self.measured }
#     fn render(&self, _origin: Point) {}
# }
xpui::testing::install();

let mut widget = Underline::new();
Node::<()>::measure(&mut widget, Size::new(200, 60));
assert_eq!(Node::<()>::size(&widget).height, 2);
# }
```

`Underline` is a `Node<M>` for *every* `M`, so both calls have to say which one
they mean. It makes no difference to a widget that sends no messages, and `()`
is the usual choice.

The fake also records what was drawn, so you can assert that a slider handed
its bounds and value to the theme and painted nothing of its own. See
[`tests/widgets.rs`](../tests/widgets.rs) for the existing ones.

**Check your test can fail.** Break the widget on purpose and confirm the test
notices. A test that passes against a broken implementation is worse than no
test, because it is believed.
