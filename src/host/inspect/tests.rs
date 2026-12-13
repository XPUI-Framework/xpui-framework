//! Every visible component reports itself, with its kind, label and state;
//! layout reports nothing.

use crate::NATURAL;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Num, yes};
use crate::geometry::{Point, Rect, Size};
use crate::testing::{self, Described};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};
use crate::*;

/// What `view` reports when measured into the test screen, focused on its
/// first stop, and rendered.
fn reported(view: impl View<u8>) -> Vec<Described> {
    let mut view = View::lower(view, Seal);
    testing::install();
    testing::reset();
    view.measure(testing::screen());
    let mut out = Interactions::new(0);
    view.interactions(Point::ORIGIN, &mut out);
    view.render(Point::ORIGIN);
    testing::descriptions()
}

fn kinds(reports: &[Described]) -> Vec<&str> {
    reports.iter().map(|report| report.kind.as_str()).collect()
}

/// The one report of `kind`.
fn one<'a>(reports: &'a [Described], kind: &str) -> &'a Described {
    let found: Vec<&Described> = reports
        .iter()
        .filter(|report| report.kind == kind)
        .collect();
    assert_eq!(found.len(), 1, "one {kind} in {reports:?}");
    found[0]
}

#[test]
fn numbers_read_as_written() {
    assert_eq!(Num::new(0).as_str(), "0");
    assert_eq!(Num::new(42).as_str(), "42");
    assert_eq!(Num::new(-7).as_str(), "-7");
    assert_eq!(Num::new(i32::MIN).as_str(), "-2147483648");
    assert_eq!(yes(true), "yes");
    assert_eq!(yes(false), "no");
}

#[test]
fn text_reports_its_words_face_and_weight() {
    let report = reported(Text::new("Wi-Fi").font(crate::host::Font::ui().bold()));
    let text = one(&report, "text");
    assert_eq!(text.label, "Wi-Fi");
    assert_eq!(
        (text.prop("font"), text.prop("bold")),
        (Some("body"), Some("yes"))
    );
    assert_eq!(text.rect.origin, Point::ORIGIN);
    assert!(text.rect.size.width > 0 && text.rect.size.height > 0);
    let small = reported(Text::new("x").font(crate::host::Font::ui_small()));
    assert_eq!(
        (
            one(&small, "text").prop("font"),
            one(&small, "text").prop("bold")
        ),
        (Some("small"), Some("no"))
    );
    let title = reported(Text::new("x").font(crate::host::Font::title()));
    assert_eq!(one(&title, "text").prop("font"), Some("title"));
}

#[test]
fn a_button_reports_its_title_style_and_focus() {
    let report = reported(Button::new("New", 1u8).style(ButtonStyle::Prominent));
    assert_eq!(kinds(&report), ["button", "text"]);
    let button = one(&report, "button");
    assert_eq!(button.label, "New");
    assert_eq!(
        (button.prop("style"), button.prop("focused")),
        (Some("prominent"), Some("yes"))
    );
    let plain = reported(Button::new("Skip", 1u8).style(ButtonStyle::Plain));
    assert_eq!(one(&plain, "button").prop("style"), Some("plain"));
    let bordered = reported(Button::new("Skip", 1u8));
    assert_eq!(one(&bordered, "button").prop("style"), Some("bordered"));
    let back = reported(BackButton::<u8>::new("Settings"));
    assert_eq!(
        (
            one(&back, "button").label.as_str(),
            one(&back, "button").prop("role")
        ),
        ("Settings", Some("back"))
    );
}

#[test]
fn controls_report_their_state() {
    let toggle = reported(Toggle::<u8>::new("Wi-Fi", true, "On", "Off").on_change(|_| 1));
    assert_eq!(
        (
            one(&toggle, "toggle").label.as_str(),
            one(&toggle, "toggle").prop("state")
        ),
        ("Wi-Fi", Some("on"))
    );
    assert_eq!(one(&toggle, "list").prop("rows"), Some("1"));
    let off = reported(Toggle::<u8>::new("Wi-Fi", false, "On", "Off"));
    assert_eq!(one(&off, "toggle").prop("state"), Some("off"));

    let slider = reported(
        Slider::<u8>::new(Reading { value: 3, max: 10 })
            .title("Light")
            .on_change(|_| 1),
    );
    let report = one(&slider, "slider");
    assert_eq!(report.label, "Light");
    assert_eq!(
        (report.prop("value"), report.prop("max")),
        (Some("3"), Some("10"))
    );
    assert_eq!(report.prop("state"), Some("focused"));

    let stepper = reported(Stepper::<u8>::ranged(Reading { value: 4, max: 9 }).title("Size"));
    let report = one(&stepper, "stepper");
    assert_eq!(report.label, "Size");
    assert_eq!(
        (report.prop("value"), report.prop("max")),
        (Some("4"), Some("9"))
    );

    let badge = reported(Badge::new("3").state(BadgeState::Done));
    assert_eq!(
        (
            one(&badge, "badge").label.as_str(),
            one(&badge, "badge").prop("state")
        ),
        ("3", Some("done"))
    );
    let wrong = reported(Badge::new("3").state(BadgeState::Wrong));
    assert_eq!(one(&wrong, "badge").prop("state"), Some("wrong"));
    let todo = reported(Badge::new("3"));
    assert_eq!(one(&todo, "badge").prop("state"), Some("todo"));

    let on = reported(IconToggle::<u8>::new(crate::host::IconRef::new(3), true));
    assert_eq!(one(&on, "toggle").prop("state"), Some("on"));
}

#[test]
fn progress_reports_how_far() {
    let bar = reported(crate::widgets::ProgressBar::new(3, 8, -1));
    assert_eq!(
        (
            one(&bar, "progress").prop("value"),
            one(&bar, "progress").prop("total")
        ),
        (Some("3"), Some("8"))
    );
    let view = reported(ProgressView::value(1, 4).label("Copying"));
    let progress = one(&view, "progress");
    assert_eq!(progress.label, "Copying");
    assert_eq!(
        (progress.prop("value"), progress.prop("total")),
        (Some("1"), Some("4"))
    );
}

#[test]
fn containers_and_pages_report_what_they_hold() {
    let list = reported(
        List::<u8>::new()
            .push(ListRow::new("A"))
            .push(ListRow::new("B")),
    );
    assert_eq!(one(&list, "list").prop("rows"), Some("2"));

    let group = reported(GroupBox::<u8>::new("Storage", Text::new("12 GB")));
    assert_eq!(one(&group, "group").label, "Storage");
    let section = reported(Section::<u8>::new("Display", Text::new("x")));
    assert_eq!(
        (
            one(&section, "group").label.as_str(),
            one(&section, "group").prop("role")
        ),
        ("Display", Some("section"))
    );
    let tile = reported(StatTile::new("Pages", "214"));
    assert_eq!(
        (
            one(&tile, "group").label.as_str(),
            one(&tile, "group").prop("value")
        ),
        ("Pages", Some("214"))
    );

    let tabs = reported(TabBar::<u8>::new(
        vec![
            Label::new(crate::host::IconRef::new(1), "One"),
            Label::new(crate::host::IconRef::new(2), "Two"),
        ],
        Some(1),
    ));
    assert_eq!(
        (
            one(&tabs, "tabs").prop("count"),
            one(&tabs, "tabs").prop("selected")
        ),
        (Some("2"), Some("1"))
    );

    let rows = (0..10).map(|number| Text::new(crate::join!("Row ", number)));
    let pages = reported(PagedView::<u8>::new(Paging::new(), 3, rows));
    let report = one(&pages, "pages");
    assert_eq!(
        (report.prop("first"), report.prop("items")),
        (Some("0"), Some("10"))
    );

    let grid = reported(CellGrid::<u8>::new(3, 2, |_, _, _| {}));
    assert_eq!(
        (
            one(&grid, "grid").prop("columns"),
            one(&grid, "grid").prop("rows")
        ),
        (Some("3"), Some("2"))
    );

    let empty = reported(ContentUnavailable::<u8>::new("No Books", "Add some."));
    assert_eq!(one(&empty, "empty").label, "No Books");
    let loading = reported(LoadingView::new("Loading"));
    assert_eq!(
        (
            one(&loading, "empty").label.as_str(),
            one(&loading, "empty").prop("loading")
        ),
        ("Loading", Some("yes"))
    );

    let dialog = reported(Modal::<u8>::confirm(
        "Start Over?",
        ["Start Over", "Keep Playing"],
    ));
    let report = one(&dialog, "dialog");
    assert_eq!(
        (report.label.as_str(), report.prop("options")),
        ("Start Over?", Some("2"))
    );
}

#[test]
fn the_bar_rules_images_and_focus_report_themselves() {
    let screen = reported(
        NavigationScreen::<u8>::new(Text::new("x"))
            .title("Library")
            .detail("3 of 8"),
    );
    let bar = one(&screen, "bar");
    assert_eq!(
        (bar.label.as_str(), bar.prop("pushed"), bar.prop("detail")),
        ("Library", Some("no"), Some("3 of 8"))
    );

    // The root bar's rule is reported too; a pushed bar adds its way back,
    // the arrow and the title, inside the bar and above the rule.
    let rule = one(&screen, "rule");
    assert_eq!(rule.prop("full"), Some("yes"));
    assert!(rule.rect.y() >= bar.rect.bottom());
    let pushed = reported(
        NavigationScreen::<u8>::new(Text::new("x"))
            .title("Wi-Fi")
            .back_button(true),
    );
    let (band, back) = (one(&pushed, "bar").rect, one(&pushed, "button"));
    assert_eq!(
        (back.label.as_str(), back.prop("role")),
        ("Wi-Fi", Some("back"))
    );
    assert!(band.x() <= back.rect.x() && back.rect.right() <= band.right());
    assert_eq!(
        (back.rect.y(), back.rect.height()),
        (band.y(), band.height())
    );
    assert!(one(&pushed, "rule").rect.y() >= back.rect.bottom());
    let bare = reported(
        NavigationScreen::<u8>::new(Text::new("x"))
            .title("Library")
            .bar_rule(false),
    );
    assert!(
        !kinds(&bare).contains(&"rule"),
        "no rule drawn, none reported"
    );

    let rule = reported(Divider::new());
    assert_eq!(one(&rule, "rule").prop("vertical"), Some("no"));

    let image = reported(Image::new(&[0u8; 8], 8, 8));
    assert_eq!(one(&image, "image").rect, Rect::new(0, 0, 8, 8));
    let icon = reported(Icon::new(crate::host::IconRef::new(5)));
    assert_eq!(one(&icon, "image").prop("icon"), Some("5"));
    let shape = reported(Rectangle::new());
    assert_eq!(one(&shape, "image").prop("of"), Some("shape"));
    let path = reported(Path::new(&[(0, 0), (4, 4)], 4));
    assert_eq!(one(&path, "image").prop("of"), Some("path"));
    let square = reported(Modifiers::<u8>::frame(
        Path::new(&[(0, 0), (4, 4)], 4).square(),
        NATURAL.width(100).height(60),
    ));
    assert_eq!(
        one(&square, "image").rect,
        Rect::new(20, 0, 60, 60),
        "a square path reports the square it draws in"
    );

    let ringed = reported(
        Modifiers::<u8>::frame(Text::new("Go"), NATURAL.width(60).height(50))
            .on_tap(1)
            .focus_ring(),
    );
    assert_eq!(one(&ringed, "focus").rect.size, Size::new(60, 50));

    let digits = reported(SegmentDigits::new(42));
    assert_eq!(one(&digits, "text").label, "42");
}

#[test]
fn layout_reports_nothing_of_its_own() {
    let stack: VStack<u8> = vstack![8; Text::new("A"), Spacer::new(), Text::new("B")];
    assert_eq!(kinds(&reported(stack)), ["text", "text"]);
    let boxed: Box<dyn Node<u8>> = Box::new(Modifiers::<u8>::padding(Text::new("A"), 4));
    let labels: Vec<String> = reported(crate::view::AnyView::from(boxed))
        .into_iter()
        .map(|report| report.label)
        .collect();
    assert_eq!(labels, ["A"]);
}

/// A value control reports the open edit's value while one is open on it, as
/// its track and number show it, and says it is being edited: the screen is
/// not told the value until the edit is confirmed. Off it, the screen's.
#[test]
fn a_value_control_reports_the_value_an_open_edit_holds() {
    let opened = |focus: usize| {
        let slider = Slider::<u8>::new(Reading { value: 3, max: 10 }).on_change(|_| 1);
        let stepper = Stepper::<u8>::ranged(Reading { value: 4, max: 9 }).on_change(|_| 2);
        let mut view = View::lower(vstack![0; slider, stepper], Seal);
        testing::install();
        testing::reset();
        view.measure(testing::screen());
        let mut out = Interactions::new(focus).editing(Some(7));
        view.interactions(Point::ORIGIN, &mut out);
        view.render(Point::ORIGIN);
        testing::descriptions()
    };
    // The standalone slider, then the stepper's own embedded track.
    let sliders = |reports: &[Described]| -> Vec<(Option<String>, Option<String>)> {
        let owned = |value: Option<&str>| value.map(String::from);
        reports
            .iter()
            .filter(|report| report.kind == "slider")
            .map(|report| (owned(report.prop("value")), owned(report.prop("state"))))
            .collect()
    };
    let pair = |value: &str, state: &str| (Some(value.into()), Some(state.into()));
    let on_slider = opened(0);
    assert_eq!(
        sliders(&on_slider),
        [pair("7", "editing"), pair("4", "idle")]
    );
    assert_eq!(one(&on_slider, "stepper").prop("value"), Some("4"));
    let on_stepper = opened(1);
    assert_eq!(one(&on_stepper, "stepper").prop("value"), Some("7"));
    assert_eq!(
        sliders(&on_stepper),
        [pair("3", "idle"), pair("7", "editing")]
    );
}

/// A component that takes no room is not there to read: it reports nothing,
/// as it draws nothing.
#[test]
fn a_component_given_no_room_reports_nothing() {
    let report = || crate::layout::Description::new("badge", "3");
    let mut view = View::<u8>::lower(Canvas::new(|_: &Pen, _: Rect| {}).describe(report()), Seal);
    testing::install();
    testing::reset();
    view.measure(Size::new(0, 40));
    view.render(Point::ORIGIN);
    let left = testing::descriptions();
    assert!(left.is_empty(), "{left:?}");
    view.measure(Size::new(30, 40));
    view.render(Point::ORIGIN);
    assert_eq!(kinds(&testing::descriptions()), ["badge"]);
}
