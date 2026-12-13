A backend draws on the canvas it was handed: the fill before the row's
words, the outline after them, each only where the style has one.

```rust
use xpui::testing::{self, TestHost};
use xpui::{App, Rect, Screen, SelectionStyle, Shape, Text, View};
# struct Shelf;
# impl Screen for Shelf {
#     type Message = ();
#     fn body(&self) -> impl View<()> { Text::new("Shelf") }
#     fn update(&mut self, _message: ()) {}
# }

testing::install();
let row = Rect::new(0, 40, 400, 60);
// What a list row does with the row selected.
let drawn = |style: SelectionStyle| {
    testing::reset();
    style.draw_background(&TestHost, row, Shape::Rounded(6));
    let behind = testing::ops_log().len();
    // ...the row's words...
    style.draw_overlay(&TestHost, row, Shape::Rounded(6));
    (behind, testing::ops_log().len() - behind)
};

// No style set: the highlight, a fill and no outline.
assert_eq!(SelectionStyle::current(), SelectionStyle::highlight());
let (fill, outline) = drawn(SelectionStyle::current());
assert!(fill > 0);
assert_eq!(outline, 0);

// An app that keeps the ring: an outline and no fill.
let _app = App::new(Shelf).selection_style(SelectionStyle::ring());
assert_eq!(SelectionStyle::current(), SelectionStyle::ring());
let (fill, outline) = drawn(SelectionStyle::current());
assert_eq!(fill, 0);
assert!(outline > 0);
```
