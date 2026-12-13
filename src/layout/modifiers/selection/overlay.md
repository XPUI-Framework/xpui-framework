
```rust
use xpui::testing::{self, TestHost};
use xpui::{Rect, SelectionStyle, Shape};

testing::install();
testing::reset();
let row = Rect::new(0, 40, 400, 60);
SelectionStyle::ring().draw_overlay(&TestHost, row, Shape::Rounded(6));
assert!(!testing::ops_log().is_empty(), "the ring round the row");

testing::reset();
SelectionStyle::highlight().draw_overlay(&TestHost, row, Shape::Rounded(6));
assert!(testing::ops_log().is_empty(), "the highlight has no outline");
```
