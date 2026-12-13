
It declares a tap, a focus stop and a double press, all sending `message`. The
double press is the device's to tell: a firmware that tells one press of
Confirm from two says so through
[`InputSource::double_pressed`](crate::host::InputSource::double_pressed), and
the runtime sends the message of the innermost `DOUBLE_PRESS` region drawn
round the focused control. Keys only: a finger's double tap is two taps. On a
device that reports no double press, the view is an ordinary `.on_tap`.

For a double press that means something else, keep the tap and put a region
round the view that takes only the double press, as a long press does:

```rust
use xpui::testing::{Interactions, Node};
use xpui::{InputMask, Modifiers, Point, Text, View, testing};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Msg {
    Open,
    Mark,
}

testing::install();
let mut book = Text::new("Persuasion")
    .on_tap(Msg::Open)
    .on_tap(Msg::Mark)
    .accepting(InputMask::DOUBLE_PRESS);
book.measure(testing::screen());
let mut out = Interactions::new(0);
book.interactions(Point::ORIGIN, &mut out);

let innermost = |kind: InputMask| {
    let item = out.items().iter().rev().find(|item| item.mask.contains(kind))?;
    item.trigger.resolve(item.rect, item.rect.x())
};
assert_eq!(innermost(InputMask::TAP), Some(Msg::Open));
assert_eq!(innermost(InputMask::DOUBLE_PRESS), Some(Msg::Mark));

// The modifier alone: one message for a tap and for a double press.
let mut both = Text::new("Emma").on_double_press(Msg::Mark);
both.measure(testing::screen());
let mut out = Interactions::new(0);
both.interactions(Point::ORIGIN, &mut out);
let mask = out.items()[0].mask;
assert!(mask.contains(InputMask::DEFAULT.union(InputMask::DOUBLE_PRESS)));
```
