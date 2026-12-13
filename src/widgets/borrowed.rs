//! Every widget that takes words borrows them: building one copies none.

use crate::screen::OverlayPanel;
use crate::testing;
use crate::testing::allocations::allocations;
use crate::{
    BackButton, Badge, Button, ContentUnavailable, GroupBox, Label, LabeledContent, ListRow,
    LoadingView, Modal, Modifiers, NavigationScreen, ProgressView, Section, Slider, StatTile,
    StatusText, Stepper, Text, Toggle,
};
use alloc::string::String;

/// The allocations building with `words` makes beyond building with none:
/// the copies made of them. An empty string is never copied, even owned.
fn copies(build: impl Fn(&str)) -> usize {
    let words = String::from("Shelf of books");
    allocations(|| build(&words)) - allocations(|| build(""))
}

#[test]
fn no_widget_copies_the_words_it_is_given() {
    testing::install();
    let each = [
        ("Text", copies(|words| drop(Text::new(words)))),
        (
            "ListRow",
            copies(|words| drop(ListRow::<()>::new(words).subtitle(words).value(words))),
        ),
        (
            "ListRow::toggle",
            copies(|words| drop(ListRow::<()>::toggle(words, true, words, words))),
        ),
        (
            "Toggle",
            copies(|words| drop(Toggle::<()>::new(words, true, words, words))),
        ),
        ("Button", copies(|words| drop(Button::new(words, ())))),
        (
            "BackButton",
            copies(|words| drop(BackButton::<()>::new(words))),
        ),
        (
            "Label",
            copies(|words| drop(Label::<()>::new(crate::host::IconRef::new(1), words))),
        ),
        ("Badge", copies(|words| drop(Badge::new(words)))),
        (
            "LabeledContent",
            copies(|words| drop(LabeledContent::new(words, words))),
        ),
        (
            "StatTile",
            copies(|words| drop(StatTile::new(words, words))),
        ),
        (
            "ContentUnavailable",
            copies(|words| drop(ContentUnavailable::<()>::new(words, words))),
        ),
        ("LoadingView", copies(|words| drop(LoadingView::new(words)))),
        (
            "Section",
            copies(|words| drop(Section::<()>::new(words, Text::new("")))),
        ),
        (
            "GroupBox",
            copies(|words| drop(GroupBox::<()>::new(words, Text::new("")))),
        ),
        (
            "Stepper",
            copies(|words| drop(Stepper::<()>::new(1).title(words))),
        ),
        (
            "Slider",
            copies(|words| drop(Slider::<()>::percent(50).title(words))),
        ),
        (
            "ProgressView",
            copies(|words| drop(ProgressView::value(1, 2).label(words))),
        ),
        // Its one line is composed from its parts, so that copy is the line.
        (
            "StatusText",
            copies(|words| drop(StatusText::new().middle(words))) - 1,
        ),
        (
            "Modal",
            copies(|words| drop(Modal::<()>::new(words, [words, words]))),
        ),
        (
            "OverlayPanel",
            copies(|words| drop(OverlayPanel::<()>::new(Text::new("")).title(words))),
        ),
        (
            "NavigationScreen",
            copies(|words| {
                let screen = NavigationScreen::<()>::new(Text::new(""));
                drop(screen.title(words).detail(words).hint(words));
            }),
        ),
        (
            "confirmation_dialog",
            copies(|words| {
                let choices = [words, words];
                drop(Modifiers::<()>::confirmation_dialog(
                    Text::new(""),
                    true,
                    words,
                    choices,
                    |_| (),
                    (),
                ));
            }),
        ),
    ];
    let copied: alloc::vec::Vec<_> = each.iter().filter(|(_, copies)| *copies > 0).collect();
    assert!(copied.is_empty(), "copied their words: {copied:?}");
}
