```rust
# use xpui::{App, NavigationScreen, Screen, Text, View};
struct Library;

impl Screen for Library {
    type Message = ();
    fn body(&self) -> impl View<()> {
        NavigationScreen::new(Text::new("No books yet"))
    }
    fn update(&mut self, _: ()) {}
}

# xpui::testing::install();
let mut app = App::new(Library);
app.render();
assert!(app.is_running() && app.depth() == 1);
assert!(xpui::testing::drawn_text().iter().any(|text| text.2 == "No books yet"));
```
