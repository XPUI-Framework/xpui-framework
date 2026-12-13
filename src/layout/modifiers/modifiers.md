Wrappers that add behaviour to any view.

All are reached through the [`Modifiers`] extension trait rather than
constructed directly, so a tree reads as a chain:

```rust
# use xpui::prelude::*;
# use xpui::{Reading, Slider};
# #[derive(Clone, Copy)]
# enum Msg { Decrement }
# xpui::testing::install();
# let (row, value) = (44, 40);
// `Text` and `Slider` are views for more than one message type, so a chain
// starting at one has to say which is meant. Inside a tree it never comes
// up: the stack knows its own and passes it down.
Modifiers::<Msg>::frame(Text::new("-"), NATURAL.width(row).height(row)).on_tap(Msg::Decrement);
Slider::<Msg>::new(Reading { value, max: 100 }).flexible();
```
