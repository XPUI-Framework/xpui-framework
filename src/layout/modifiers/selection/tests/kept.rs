//! Every style comes back as it was set, round a view or by the theme.

use super::super::{SelectionStyle, set_theme_style, storage};
use crate::geometry::Insets;
use crate::host::{Ink, Shape};
use crate::testing;

#[test]
fn every_style_is_kept_as_it_was_set() {
    testing::install();
    testing::reset();
    let styles = [
        SelectionStyle::none(),
        SelectionStyle::ring(),
        SelectionStyle::filled(Ink::White).stroke(5, Ink::Grey),
        SelectionStyle::highlight(),
        SelectionStyle::filled(Ink::Grey).stroke(255, Ink::LightGrey),
        SelectionStyle::none()
            .stroke(255, Ink::Black)
            .shape(Shape::Rounded(900))
            .offset(Insets {
                top: -128,
                right: 7,
                bottom: 0,
                left: -3,
            }),
        SelectionStyle::filled(Ink::Black).shape(Shape::Capsule),
        SelectionStyle::filled(Ink::Black).shape(Shape::Circle),
        SelectionStyle::filled(Ink::Black).shape(Shape::Rect),
    ];
    for style in styles {
        let outer = storage::set(Some(style));
        assert_eq!(storage::get(), Some(style), "set round a view");
        storage::restore(outer);
        set_theme_style(style);
        assert_eq!(storage::get(), Some(style), "answered by the theme");
    }
    testing::reset();
    assert_eq!(storage::get(), None);
}
