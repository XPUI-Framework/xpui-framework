A list that loads its next page as the reader nears its end puts it
on a row a few from the last.

In a [`LazyVStack`](crate::LazyVStack), a row comes into sight when a
frame builds it in sight and the frame before did not: scrolled to,
it sends once, and again only after it has left and come back.
Anywhere else, on the first frame it is in sight (in a scroll view,
when it meets what the scroll view shows: a view far down a long one
waits to be scrolled to), and again when the screen shows once more
after another covered it. It sends
once the frame that shows it is on the panel, one view a frame, as
any message goes to the screen's `update`. It draws, sizes and
declares as this view does.

```rust
# use xpui::prelude::*;
# use xpui::{CONTROL_SPACING, LazyVStack, ScrollView};
# #[derive(Clone)]
# enum Msg { Open(usize), More }
# xpui::testing::install();
let shown = 60;
let rows = LazyVStack::new(
    CONTROL_SPACING,
    ForEach::new(0..shown, move |row| {
        let book = Text::new("Book").on_tap(Msg::Open(row)).focus_ring();
        // Three rows before the last: load the next page.
        match row + 3 == shown {
            true => Either::First(book.on_appear(Msg::More)),
            false => Either::Second(book),
        }
    }),
);
let _: ScrollView<Msg> = ScrollView::new(rows);
```
