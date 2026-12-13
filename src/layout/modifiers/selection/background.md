
```rust
use xpui::testing::{self, TestHost};
use xpui::{Ink, Rect, SelectionStyle, Shape};

testing::install();
testing::reset();
let row = Rect::new(0, 40, 400, 60);
SelectionStyle::filled(Ink::Grey).draw_background(&TestHost, row, Shape::Rect);
assert!(!testing::ops_log().is_empty(), "the band behind the row");

testing::reset();
SelectionStyle::ring().draw_background(&TestHost, row, Shape::Rect);
assert!(testing::ops_log().is_empty(), "the ring has no fill");
```
