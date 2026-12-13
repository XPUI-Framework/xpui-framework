use crate::geometry::Point;
use crate::host::{Shape, ThemeMetric};
use crate::layout::Modifiers;
use crate::testing::{self, Node};
use crate::view::View;
use crate::widgets::{BarButton, Circle, Path};
use crate::{NavigationScreen, Text};

const LINE: &[(i8, i8)] = &[(0, 0), (4, 0)];

/// The width of every line and outline `view` draws, with the theme's
/// stroke at `theme`.
fn widths(theme: i32, view: impl View<u8>) -> Vec<String> {
    testing::install();
    testing::reset();
    testing::set_metric(ThemeMetric::Stroke, theme);
    let mut node = testing::lower(view);
    node.measure(testing::screen());
    node.render(Point::ORIGIN);
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter_map(|line| {
            let width = line
                .split("width=")
                .nth(1)
                .or(line.split("stroke=").nth(1))?;
            Some(width.split(' ').next()?.to_owned())
        })
        .collect()
}

/// A path with no width of its own takes the stroke in force round it,
/// the nearest one; with none, the theme's; with neither, a pixel.
#[test]
fn a_path_with_no_width_takes_the_stroke_in_force() {
    let path = || Path::new(LINE, 4);
    assert_eq!(widths(0, path()), ["1"]);
    assert_eq!(widths(2, path()), ["2"]);
    // Named with its message type: a path is a view for any of them.
    let stroked = |width: i32| Modifiers::<u8>::line_width(path(), width);
    assert_eq!(widths(0, stroked(3)), ["3"]);
    assert_eq!(widths(2, stroked(3).line_width(5)), ["3"]);
    assert_eq!(
        widths(0, crate::hstack![0; stroked(3), path()].line_width(4)),
        ["3", "4"]
    );
}

/// A bar button's glyph draws its hairlines as wide as the stroke in
/// force, the screen's toolbar included.
#[test]
fn a_bar_glyph_takes_the_stroke_in_force() {
    let help = Modifiers::<u8>::line_width(BarButton::help(1), 2);
    assert_eq!(widths(0, help)[0], "2");
    let screen = NavigationScreen::new(Text::new("x")).toolbar([BarButton::help(1)]);
    assert_eq!(widths(0, screen.line_width(3))[0], "3");
}

/// A width the element names is its own: `Path::stroke(1)` is a pixel
/// under any stroke, and a shape's outline keeps its width.
#[test]
fn an_explicit_width_wins_even_one() {
    let row = crate::hstack![0; Path::new(LINE, 4).stroke(1), Circle::new().stroke(4)];
    assert_eq!(widths(2, row.line_width(5)), ["1", "4"]);
    let outlined =
        Text::new("a").background(Shape::Rect, crate::Paint::Stroke(1, crate::Ink::Black));
    assert_eq!(widths(0, outlined.line_width(3)), ["1"]);
}
