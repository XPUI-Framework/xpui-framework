`context` is the row a component stands for, so each row's messages say
which.

```rust
# use xpui::{Modifiers, Text, VStack, vstack};
#[derive(Clone, Copy)]
enum RowMsg { Open, Delete }
#[derive(Clone, Copy)]
enum Msg { Row(usize, RowMsg) }

# xpui::testing::install();
let row = |index: usize| Text::new("Emma").on_tap(RowMsg::Open).map_with(index, Msg::Row);
let list: VStack<Msg> = vstack![8; row(0), row(1)];
# let _ = RowMsg::Delete;
```
