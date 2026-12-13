

This view declares the taps and decides the size; `look` is offered
that size and only painted. Both are built with the body, and the
choice is made once focus is known, as the frame is painted.

```rust
# use xpui::{Ink, Modifiers, Shape, Text, VStack, vstack};
# #[derive(Clone, Copy)]
# enum Msg { Open(usize) }
# xpui::testing::install();
let card = |index: usize, focused: bool| {
    let ink = if focused { Ink::White } else { Ink::Black };
    let paint = if focused { Ink::Black.into() } else { xpui::Paint::Stroke(1, ink) };
    Text::new("Emma").foreground(ink).padding(8).background(Shape::Rect, paint)
};
let shelf: VStack<Msg> = vstack![8;
    card(0, false).on_tap(Msg::Open(0)).when_focused(card(0, true)),
    card(1, false).on_tap(Msg::Open(1)).when_focused(card(1, true)),
];
```
