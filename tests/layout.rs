//! Layout regression tests.
//!
//! These run against the deterministic doubles in `xpui::testing`,
//! so they need neither hardware nor the simulator. The property they defend is
//! the one that kept breaking by hand: everything a screen draws has to land
//! inside the region the theme reserved for it.

use xpui::NATURAL;
use xpui::modified::Padding;
use xpui::testing::{
    self, CONTENT_BOTTOM, CONTENT_TOP, Interactions, Node, RectKind, SCREEN_HEIGHT, SCREEN_WIDTH,
    SIDE_PADDING, VERTICAL_SPACING,
};
use xpui::{
    Font, Grid, HStack, Modifiers, NavigationScreen, OverlayPanel, Point, Rectangle, Scrim, Size,
    Spacer, Text, VStack, hstack, vstack,
};

fn screen_size() -> Size {
    testing::install();
    Size::new(SCREEN_WIDTH, SCREEN_HEIGHT)
}

/// A screen shaped like a real settings page: labelled fields, a flexible gap,
/// then a footer pinned to the bottom.
fn info_screen() -> NavigationScreen<'static, ()> {
    let field = |label: &'static str, value: &'static str| {
        vstack![4;
            Text::new(label).font(Font::ui_small()),
            Text::new(value).bold(),
        ]
    };

    NavigationScreen::new(vstack![20;
        field("Firmware Version", "1.5.0-x4pro"),
        field("Device", "xteink_x4_pro"),
        field("Battery", "72%"),
        Spacer::new(),
        Text::new("footer"),
    ])
}

fn layout_and_capture(view: &mut dyn Node<()>) -> Vec<testing::TextDraw> {
    testing::reset();
    view.measure(screen_size());
    view.render(Point::ORIGIN);
    testing::drawn_text()
}

/// A flexible spacer measured against the whole screen on top of its fixed
/// siblings lands the footer hundreds of pixels below the panel, and the
/// renderer logs a write per pixel.
#[test]
fn every_draw_lands_inside_the_content_band() {
    let mut screen = testing::lower(info_screen());
    let draws = layout_and_capture(&mut screen);

    assert!(!draws.is_empty(), "the screen drew nothing at all");

    // The bar's title is the one draw above the content, and it is the bar's.
    let title = xpui::host::ScreenChrome::screen_title();
    let (bar, content): (Vec<_>, Vec<_>) = draws.into_iter().partition(|draw| draw.2 == title);
    assert_eq!(bar.len(), 1, "the bar draws the title once");
    assert!(
        bar[0].1 < CONTENT_TOP,
        "the title is in the bar, above the content"
    );

    for (x, y, text, font_id, _style) in content {
        let width = testing::text_width(&text, font_id);
        let bottom = y + testing::line_height(font_id);

        assert!(
            y >= CONTENT_TOP,
            "{text:?} at y={y} overlaps the header band (content starts at {CONTENT_TOP})"
        );
        assert!(
            bottom <= CONTENT_BOTTOM,
            "{text:?} ends at y={bottom}, under the button hints at {CONTENT_BOTTOM}"
        );
        assert!(
            x >= SIDE_PADDING,
            "{text:?} at x={x} ignores the theme side padding of {SIDE_PADDING}"
        );
        assert!(
            x + width <= SCREEN_WIDTH - SIDE_PADDING,
            "{text:?} runs past the right side padding"
        );
    }
}

/// A spacer must resolve against the content band, not the whole screen.
#[test]
fn spacer_pushes_the_footer_to_the_bottom_of_the_band() {
    let mut screen = testing::lower(info_screen());
    let draws = layout_and_capture(&mut screen);

    let (_, footer_y, footer_text, footer_font, _) = draws.last().unwrap().clone();
    assert_eq!(footer_text, "footer");

    let footer_bottom = footer_y + testing::line_height(footer_font);
    assert!(
        footer_bottom <= CONTENT_BOTTOM,
        "footer bottom {footer_bottom} spills past the band at {CONTENT_BOTTOM}"
    );
    assert!(
        footer_bottom > CONTENT_BOTTOM - 40,
        "footer at {footer_bottom} was not pushed down to the bottom of the band"
    );
}

/// Without a flexible child a stack reports its natural height rather than
/// stretching to whatever it was offered.
#[test]
fn stack_without_a_spacer_reports_its_natural_height() {
    let mut stack = VStack::<()>::new(10)
        .push(Text::new("one"))
        .push(Text::new("two"));

    stack.measure(screen_size());

    let line = testing::line_height(1003); // the UI family the doubles hand out
    assert_eq!(stack.size().height, line * 2 + 10);
}

/// A square board offered the whole height takes the width and leaves the
/// keys under it a sliver; keeping room for them makes the board give way.
#[test]
fn keep_room_makes_a_square_board_give_way_to_the_keys_under_it() {
    let rects = |least: Option<i32>| {
        testing::install();
        testing::reset();
        let board = Grid::new(3, 9, |_| Rectangle::new().stroke(1)).square();
        let keys = Modifiers::<()>::flexible(Rectangle::new());
        let stack = vstack![10; board, keys, Text::new("tip")];
        let mut view: Box<dyn Node<()>> = match least {
            Some(least) => Box::new(stack.keep_room(least)),
            None => Box::new(stack),
        };
        view.measure(Size::new(300, 400));
        view.render(Point::ORIGIN);
        let lines = testing::ops_log().into_iter().map(|op| op.to_line());
        lines
            .filter(|line| line.contains("rect"))
            .collect::<Vec<_>>()
    };
    let tip = testing::line_height(1003);
    // Without: cells of 100, and the keys get what the board and the tip leave.
    let squeezed = rects(None);
    assert_eq!(squeezed[0], "shape       (0,0 100x100) rect stroke=1");
    let keys = 400 - 300 - tip - 20;
    let want = format!("shape       (0,310 300x{keys}) rect fill");
    assert_eq!(squeezed[9], want);
    // Keeping 120 for them: the board gives up what is missing.
    let kept = rects(Some(120));
    let cell = (400 - 120 - tip - 20) / 3;
    let left = (300 - 3 * cell) / 2;
    assert_eq!(
        kept[0],
        format!("shape       ({left},0 {cell}x{cell}) rect stroke=1")
    );
    let keys = 400 - 3 * cell - tip - 20;
    let want = format!("shape       (0,{} 300x{keys}) rect fill", 3 * cell + 10);
    assert_eq!(kept[9], want);
    assert!(keys >= 120, "{keys}");
}

/// Text is sized from the firmware's font metrics, not an estimate. Guessing
/// is what let content drift off the bottom of the screen.
#[test]
fn text_measures_with_real_font_metrics() {
    let mut text = Text::new("hello");
    Node::<()>::measure(&mut text, screen_size());

    let font_id = 1003;
    let size = Node::<()>::size(&text);
    assert_eq!(size.height, testing::line_height(font_id));
    assert_eq!(size.width, testing::text_width("hello", font_id));
}

/// Bold must actually change the style handed to the renderer, not return
/// `self` unchanged.
#[test]
fn bold_reaches_the_renderer() {
    let mut plain = Text::new("x");
    let mut bold = Text::new("x").bold();

    testing::reset();
    Node::<()>::measure(&mut plain, screen_size());
    Node::<()>::render(&plain, Point::ORIGIN);
    Node::<()>::measure(&mut bold, screen_size());
    Node::<()>::render(&bold, Point::ORIGIN);

    let draws = testing::drawn_text();
    assert_eq!(
        draws[0].4, 0,
        "plain text should draw with the regular style"
    );
    assert_eq!(draws[1].4, 1, "bold text should draw with the bold style");
}

/// Padding insets on every edge and grows the measured size accordingly.
#[test]
fn padding_insets_its_child() {
    let mut padded: Padding<()> = Text::new("x").padding(12);
    padded.measure(screen_size());

    testing::reset();
    padded.render(Point::ORIGIN);
    let (x, y, ..) = testing::drawn_text()[0];

    assert_eq!((x, y), (12, 12));
    assert_eq!(
        Node::<()>::size(&padded).height,
        testing::line_height(1003) + 24
    );
}

/// A font the build omitted must be inert rather than drawing with a bad id.
#[test]
fn unavailable_fonts_do_not_draw() {
    // A build that compiled this face out hands back UNAVAILABLE.
    let missing = Font::UNAVAILABLE;
    assert!(!missing.is_available());
    assert_eq!(missing.line_height(), 0);

    let mut text = Text::new("invisible").font(missing);
    Node::<()>::measure(&mut text, screen_size());

    testing::reset();
    Node::<()>::render(&text, Point::ORIGIN);
    assert!(
        testing::drawn_text().is_empty(),
        "text in an unavailable font should draw nothing"
    );
}

/// A `Spacer` is offered the full cross extent and records it. If that counted
/// towards the stack's size, a row holding one would be as tall as the space it
/// was offered — which is what made the frontlight panel's header row 750px
/// tall, pushed both sliders off the bottom of the screen, and left the overlay
/// covering the whole panel.
///
/// The existing spacer tests miss this: `every_draw_lands_inside_the_content_band`
/// uses a `VStack`, where filling the cross axis is harmless because siblings
/// already span the width.
#[test]
fn a_spacer_does_not_stretch_the_row_it_sits_in() {
    let text_height = {
        let mut text = Text::new("Brightness");
        Node::<()>::measure(&mut text, screen_size());
        Node::<()>::size(&text).height
    };

    let mut row: HStack<()> = hstack![10;
        Text::new("Brightness"),
        Spacer::new(),
        Text::new("60%"),
    ];
    row.measure(screen_size());

    assert_eq!(
        row.size().height,
        text_height,
        "a row should be as tall as its content, not as tall as the space offered"
    );
    assert_eq!(
        row.size().width,
        SCREEN_WIDTH,
        "the spacer should still absorb the width"
    );
}

/// The band an overlay panel clears, as `(x, y, width, height)`: the one
/// rect it fills white, laid out and painted over the whole screen.
fn panel_band(panel: OverlayPanel<'_, ()>) -> (i32, i32, i32, i32) {
    panel_band_in(panel, screen_size())
}

/// [`panel_band`], laid out in `offered` rather than the whole screen.
fn panel_band_in(panel: OverlayPanel<'_, ()>, offered: Size) -> (i32, i32, i32, i32) {
    let mut panel = testing::lower(panel);
    panel.measure(offered);
    testing::reset();
    panel.render(Point::ORIGIN);
    let bands: Vec<_> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            testing::DrawOp::Shape {
                rect,
                stroke: None,
                ink: xpui::Ink::White,
                ..
            } => Some((rect.x(), rect.y(), rect.width(), rect.height())),
            _ => None,
        })
        .collect();
    assert_eq!(bands.len(), 1, "one band cleared, got {bands:?}");
    bands[0]
}

/// An overlay's height must come from its content: the panel paints only its own
/// band and uses the same height as the threshold below which a tap dismisses it.
/// When it measured to the full screen, it wiped the framebuffer it exists to
/// preserve and no touch could ever reach the dismiss region.
#[test]
fn an_overlay_panel_is_sized_by_its_content() {
    let (_, _, width, height) = panel_band(OverlayPanel::new(vstack![10;
        hstack![10; Text::new("Brightness"), Spacer::new(), Text::new("60%")],
        Text::new("Warmth"),
    ]));

    assert!(
        height > CONTENT_TOP,
        "the panel must clear the header band, got {height}"
    );
    assert!(
        height < SCREEN_HEIGHT / 2,
        "two rows of content should not fill half the screen, got {height}"
    );
    assert_eq!(width, SCREEN_WIDTH, "a drop-down spans the width");
}

/// Content as tall as the screen allows is offered the screen less the
/// header and the padding above and below it, so it ends inside the band.
#[test]
fn an_overlay_panel_offers_its_content_the_screen_less_header_and_padding() {
    testing::install();
    let mut panel = testing::lower(OverlayPanel::<()>::new(Rectangle::new()));
    panel.measure(screen_size());
    testing::reset();
    panel.render(Point::ORIGIN);
    let content: Vec<_> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            testing::DrawOp::Shape {
                rect,
                stroke: None,
                ink: xpui::Ink::Black,
                ..
            } if rect.width() < SCREEN_WIDTH => Some((rect.y(), rect.height())),
            _ => None,
        })
        .collect();
    assert_eq!(
        content,
        [(CONTENT_TOP, SCREEN_HEIGHT - CONTENT_TOP - VERTICAL_SPACING)]
    );
}

/// Content taller than the screen never makes the band taller than the
/// screen: the band is cleared and edged at the screen's height, and what
/// does not fit runs off its bottom.
#[test]
fn an_overlay_panel_is_never_taller_than_the_screen() {
    let tall = Modifiers::<()>::frame(
        Rectangle::new(),
        NATURAL.width(100).height(2 * SCREEN_HEIGHT),
    );
    let (x, y, width, height) = panel_band(OverlayPanel::new(tall));
    assert_eq!((x, y, width, height), (0, 0, SCREEN_WIDTH, SCREEN_HEIGHT));
}

/// A panel is laid out in what it is offered, not in the screen it may not
/// fill: as wide as the offer, and never taller than it.
#[test]
fn an_overlay_panel_keeps_to_what_it_is_offered() {
    screen_size();
    let offered = Size::new(200, 300);
    let (x, y, width, _) = panel_band_in(OverlayPanel::new(Text::new("Warmth")), offered);
    assert_eq!(
        (x, y, width),
        (0, 0, 200),
        "the offer's width, not the screen's"
    );
    let tall = Modifiers::<()>::frame(
        Rectangle::new(),
        NATURAL.width(100).height(2 * SCREEN_HEIGHT),
    );
    let band = panel_band_in(OverlayPanel::new(tall), offered);
    assert_eq!(band, (0, 0, 200, 300), "the offer's height at most");
}

/// The dismiss target is the strip as drawn, never grown to a finger's
/// reach: a thin strip under a tall panel must not take taps meant for
/// the bottom of the panel.
#[test]
fn a_thin_strip_dismisses_only_where_it_shows() {
    let strip = 10;
    let content = SCREEN_HEIGHT - CONTENT_TOP - VERTICAL_SPACING - strip;
    let content = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(100).height(content));
    let mut panel = testing::lower(OverlayPanel::new(content).on_scrim_tap(9u8));
    panel.measure(screen_size());
    let mut out = Interactions::new(0);
    panel.interactions(Point::ORIGIN, &mut out);
    let rects: Vec<_> = out
        .items()
        .iter()
        .map(|item| (item.rect, item.reach()))
        .collect();
    let showing = xpui::Rect::new(0, SCREEN_HEIGHT - strip, SCREEN_WIDTH, strip);
    assert_eq!(rects, [(showing, showing)]);
}

/// With nothing showing below the panel there is nothing to tap: a strip of
/// no height declares no target, so no touch near it closes the panel.
#[test]
fn a_panel_with_no_strip_has_nothing_to_tap() {
    let declared = |panel: OverlayPanel<'static, u8>, offered: Size| {
        let mut panel = testing::lower(panel);
        panel.measure(offered);
        let mut out = Interactions::new(0);
        panel.interactions(Point::ORIGIN, &mut out);
        out.items().len()
    };
    let tall = Modifiers::<u8>::frame(
        Rectangle::new(),
        NATURAL.width(100).height(2 * SCREEN_HEIGHT),
    );
    let panel = OverlayPanel::new(tall).scrim(Scrim::Dim).on_scrim_tap(9);
    assert_eq!(
        declared(panel, screen_size()),
        0,
        "content filling the screen"
    );
    let panel = OverlayPanel::new(Text::new("x")).on_scrim_tap(9);
    assert_eq!(
        declared(panel, Size::new(0, 0)),
        0,
        "a panel offered nothing"
    );
}

/// The scrim must cover exactly the strip the panel leaves showing, and must be
/// a scrim rather than a fill: a filled rect would erase the screen underneath,
/// which is the one thing an overlay exists to preserve.
#[test]
fn a_dimmed_overlay_scrims_exactly_the_area_below_it() {
    let panel = || {
        OverlayPanel::new(vstack![10;
            Text::new("Brightness"),
            Text::new("Warmth"),
        ])
        .scrim(Scrim::Dim)
    };
    let (_, _, _, panel_height) = panel_band(panel());
    let mut panel = testing::lower(panel());
    panel.measure(screen_size());
    xpui::testing::reset();
    panel.render(Point::ORIGIN);

    let scrims: Vec<_> = xpui::testing::drawn_rects()
        .into_iter()
        .filter(|(_, _, _, _, kind)| *kind == RectKind::Scrim)
        .collect();

    assert_eq!(
        scrims.len(),
        1,
        "expected exactly one scrim, got {scrims:?}"
    );
    assert_eq!(
        scrims[0],
        (
            0,
            panel_height,
            SCREEN_WIDTH,
            SCREEN_HEIGHT - panel_height,
            RectKind::Scrim
        ),
        "the scrim must start where the panel ends and reach the screen bottom"
    );
}

/// A screen that sets no title of its own must still get one: both roots defer
/// to the activity's translated title, and the framework has to resolve that
/// before it reaches the host. Passing `None` straight through meant "draw no
/// title", which painted an empty header band on the real device.
#[test]
fn a_root_without_an_explicit_title_draws_the_screens_own() {
    let mut root: Box<dyn Node<()>> = Box::new(testing::lower(OverlayPanel::new(Text::new("x"))));
    testing::reset();
    root.measure(screen_size());
    root.render(Point::ORIGIN);

    assert_eq!(
        testing::drawn_headers(),
        vec![Some(xpui::host::ScreenChrome::screen_title().to_string())],
        "OverlayPanel should draw the screen's own title, not an empty header"
    );

    testing::reset();
    let mut screen = testing::lower(NavigationScreen::<()>::new(Text::new("x")));
    screen.measure(screen_size());
    screen.render(Point::ORIGIN);
    let title = xpui::host::ScreenChrome::screen_title();
    assert!(
        testing::drawn_text().iter().any(|draw| draw.2 == title),
        "NavigationScreen should draw the screen's own title in its bar"
    );
}

/// Dimming is opt-in: without it an overlay leaves the screen below untouched.
#[test]
fn an_overlay_does_not_dim_unless_asked() {
    xpui::testing::reset();

    let mut panel = testing::lower::<()>(OverlayPanel::new(Text::new("Brightness")));
    panel.measure(screen_size());
    panel.render(Point::ORIGIN);

    assert!(
        !xpui::testing::drawn_rects()
            .iter()
            .any(|(_, _, _, _, kind)| *kind == RectKind::Scrim),
        "no scrim should be drawn by default"
    );
}

/// What looks dimmed and what dismisses on tap must be the same region — they
/// are derived from one another, and this pins that they stay so.
#[test]
fn the_dimmed_area_is_the_area_that_dismisses() {
    xpui::testing::reset();

    let mut panel = testing::lower(
        OverlayPanel::new(Text::new("Brightness"))
            .scrim(Scrim::Dim)
            .on_scrim_tap(()),
    );
    panel.measure(screen_size());
    panel.render(Point::ORIGIN);

    let scrim = xpui::testing::drawn_rects()
        .into_iter()
        .find(|(_, _, _, _, kind)| *kind == RectKind::Scrim)
        .expect("a dimmed panel draws a scrim");

    let mut interactions = Interactions::new(0);
    panel.interactions(Point::ORIGIN, &mut interactions);
    let tap = interactions
        .items()
        .first()
        .expect("a dismissable panel declares the region below it");

    assert_eq!(
        (scrim.0, scrim.1, scrim.2, scrim.3),
        (
            tap.rect.x(),
            tap.rect.y(),
            tap.rect.width(),
            tap.rect.height()
        ),
        "the dimmed strip and the dismiss target must coincide"
    );
}

/// Accented words reach the host as they were written: whole, cut short
/// with an ellipsis, and wrapped, every run on a character boundary. A box
/// where a letter should be is the host's font missing the glyph.
#[test]
fn accented_text_reaches_the_host_unchanged() {
    const TITLE: &str = "Le Mystère de la chambre jaune";

    let mut whole = testing::lower(Text::new(TITLE));
    let draws = layout_and_capture(&mut whole);
    assert_eq!(draws[0].2, TITLE, "whole");

    // Room for 14 characters: 12 and the ellipsis stay narrower than it.
    let width = testing::text_width("Le Mystère de ", 1003);
    let mut cut = testing::lower(Text::new(TITLE).frame(NATURAL.width(width)));
    let runs: Vec<String> = layout_and_capture(&mut cut)
        .into_iter()
        .map(|draw| draw.2)
        .collect();
    assert_eq!(runs, ["Le Mystère d", "…"], "cut short");

    let mut wrapped = testing::lower(Text::new(TITLE).wrap().frame(NATURAL.width(width)));
    let lines: Vec<String> = layout_and_capture(&mut wrapped)
        .into_iter()
        .map(|draw| draw.2)
        .collect();
    assert_eq!(lines[0], "Le Mystère de", "wrapped");
}
