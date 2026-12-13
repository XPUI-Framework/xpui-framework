//! The theme's style is a screen's unless its root sets one of its own.

use crate::host::{Ink, ThemeMetric};
use crate::layout::{Modifiers, SelectionStyle, VStack};
use crate::screen::{Driver, Runtime, Screen};
use crate::testing;
use crate::view::{Either, View};
use crate::widgets::Button;

/// One button, focused as a screen opens, its root styled by `own` when
/// there is one.
struct Shelf {
    own: Option<SelectionStyle>,
}

impl Screen for Shelf {
    type Message = u8;

    fn body(&self) -> impl View<u8> {
        let root = VStack::new(0).push(Button::new("Go", 1u8));
        match self.own {
            Some(style) => Either::First(root.selection_style(style)),
            None => Either::Second(root),
        }
    }

    fn update(&mut self, _message: u8) {}
}

/// The draw log of a [`Shelf`] under a theme that marks a selection with a
/// grey band.
fn painted(own: Option<SelectionStyle>) -> Vec<String> {
    testing::install();
    testing::reset();
    let band = SelectionStyle::filled(Ink::Grey);
    for metric in [ThemeMetric::Selection, ThemeMetric::SelectionOffset] {
        testing::set_metric(metric, band.metric(metric));
    }
    let mut runtime = Runtime::new(Shelf { own });
    runtime.render();
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

#[test]
fn a_screen_that_sets_no_style_marks_its_focus_in_the_theme_s() {
    let lines = painted(None);
    assert!(
        lines.iter().any(|line| line.ends_with("capsule fill grey")),
        "the theme's band behind the button: {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "no ring: {lines:?}"
    );
}

#[test]
fn a_style_at_a_screen_s_root_overrides_the_theme_s() {
    let lines = painted(Some(SelectionStyle::ring()));
    assert!(
        lines.iter().any(|line| line.ends_with("capsule stroke=3")),
        "the root's ring round the button: {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("grey")),
        "no band: {lines:?}"
    );
}
