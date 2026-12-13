A frame is written out, built from [`NATURAL`](crate::NATURAL) by its
methods, or made by [`frame!`](crate::frame!).

```rust
# use xpui::prelude::*;
# use xpui::Alignment2D;
Modifiers::<()>::frame(Text::new("OK"), NATURAL.width(44).height(44));
Modifiers::<()>::frame(Text::new("Title"), frame!(max_width: INFINITY, alignment: Alignment2D::LEADING));
Modifiers::<()>::frame(Text::new("Note"), Frame { min_height: 44, ..NATURAL });
```

A fixed size is what the child is offered and what the frame is,
whatever the child takes: a bigger child overflows about the
alignment. A least or a most holds the child's size toward what the
frame is offered; a most of [`INFINITY`](crate::INFINITY) takes all
of it, and makes the frame flexible in a stack.

A least above a most on one axis, `min_width: 100` with `max_width: 40`,
is a mistake: a debug build panics on it when the frame is laid out.
