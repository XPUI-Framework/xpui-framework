//! A finger held, a tap outside a dialog, and the two system gestures.
//!
//! The fake host reports no touch and no gestures, so these run over a host of
//! their own: every drawing and measuring call goes to the fake, and the input
//! is whatever the test put in the atomics below. `Ui::new` is the one safe way
//! to install such a host. It is built and dropped straight away, which leaves
//! the host installed, and the frames are then driven by hand: `Ui` has no verb
//! for a finger resting on the panel, or for a gesture.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

use xpui::host::{
    Chrome, Clock, ControlState, FontId, FontRole, FontStyle, Hint, IconRef, InputSource, RowField,
    Surface, TextMetrics, ThemeMetric,
};
use xpui::screen::Screen;
use xpui::testing::{self, Drive, SCREEN_HEIGHT, TestHost, Ui};
use xpui::{
    App, HintMode, InputMask, Key, Modifiers, NavigationScreen, Point, Rect, Size, SwipeDir, Text,
    View, dismiss, vstack,
};
#[cfg(feature = "touch")]
use xpui::{BackButton, BarButton, List, ListRow, Modal, NATURAL, Popup, Theme};

// -- the host ------------------------------------------------------------------

/// Input a test sets, over the fake's drawing.
struct Finger {
    now: AtomicU32,
    /// `Key as u8 + 1`, or `0` for none.
    pressed: AtomicU8,
    down: AtomicBool,
    released: AtomicBool,
    tapped: AtomicBool,
    x: AtomicI32,
    y: AtomicI32,
    back: AtomicBool,
    home: AtomicBool,
    /// An upward swipe this frame.
    swiped: AtomicBool,
    /// Whether the board has keys: an X4 Pro's until a test says it has
    /// none. Not this frame's input, so `clear` leaves it.
    keys: AtomicBool,
}

static FINGER: Finger = Finger {
    now: AtomicU32::new(0),
    pressed: AtomicU8::new(0),
    down: AtomicBool::new(false),
    released: AtomicBool::new(false),
    tapped: AtomicBool::new(false),
    x: AtomicI32::new(0),
    y: AtomicI32::new(0),
    back: AtomicBool::new(false),
    home: AtomicBool::new(false),
    swiped: AtomicBool::new(false),
    keys: AtomicBool::new(true),
};

static FAKE: TestHost = TestHost;

impl Finger {
    /// Forgets this frame's input. The clock stays where it is.
    fn clear(&self) {
        self.pressed.store(0, Ordering::Relaxed);
        self.down.store(false, Ordering::Relaxed);
        self.released.store(false, Ordering::Relaxed);
        self.tapped.store(false, Ordering::Relaxed);
        self.back.store(false, Ordering::Relaxed);
        self.home.store(false, Ordering::Relaxed);
        self.swiped.store(false, Ordering::Relaxed);
    }

    fn at(&self, point: Point) {
        self.x.store(point.x, Ordering::Relaxed);
        self.y.store(point.y, Ordering::Relaxed);
    }

    fn point(&self) -> Point {
        Point::new(
            self.x.load(Ordering::Relaxed),
            self.y.load(Ordering::Relaxed),
        )
    }
}

/// One frame at `millis`: `input` sets what the frame carries, then the app
/// ticks and paints if asked, then the frame's input is forgotten.
fn frame(app: &mut App, millis: u32, input: impl FnOnce(&Finger)) {
    FINGER.now.store(millis, Ordering::Relaxed);
    input(&FINGER);
    app.tick();
    app.render_if_dirty();
    FINGER.clear();
}

/// A finger resting at `point`.
fn held(point: Point) -> impl FnOnce(&Finger) {
    move |finger| {
        finger.at(point);
        finger.down.store(true, Ordering::Relaxed);
    }
}

/// The finger lifting at `point`, completing a tap there.
fn lifted(point: Point) -> impl FnOnce(&Finger) {
    move |finger| {
        finger.at(point);
        finger.released.store(true, Ordering::Relaxed);
        finger.tapped.store(true, Ordering::Relaxed);
    }
}

impl InputSource for Finger {
    fn was_pressed(&self, button: Key) -> bool {
        self.pressed.load(Ordering::Relaxed) == button as u8 + 1
    }
    fn is_pressed(&self, _button: Key) -> bool {
        false
    }
    fn was_released(&self, _button: Key) -> bool {
        false
    }
    fn has_touch(&self) -> bool {
        self.down.load(Ordering::Relaxed)
            || self.released.load(Ordering::Relaxed)
            || self.tapped.load(Ordering::Relaxed)
    }
    fn has_left_right_keys(&self) -> bool {
        false
    }
    fn has_keys(&self) -> bool {
        self.keys.load(Ordering::Relaxed)
    }
    fn has_touchscreen(&self) -> bool {
        true
    }
    fn tap(&self) -> Option<Point> {
        self.tapped.load(Ordering::Relaxed).then(|| self.point())
    }
    fn touch_held(&self) -> Option<Point> {
        self.down.load(Ordering::Relaxed).then(|| self.point())
    }
    fn touch_released(&self) -> bool {
        self.released.load(Ordering::Relaxed)
    }
    fn swipe(&self) -> SwipeDir {
        match self.swiped.load(Ordering::Relaxed) {
            true => SwipeDir::Up,
            false => SwipeDir::None,
        }
    }
    fn was_back_gesture(&self) -> bool {
        self.back.load(Ordering::Relaxed)
    }
    fn was_home_gesture(&self) -> bool {
        self.home.load(Ordering::Relaxed)
    }
}

impl Clock for Finger {
    fn millis(&self) -> u32 {
        self.now.load(Ordering::Relaxed)
    }
}

impl Drive for Finger {
    fn begin(&self, millis: u32) {
        self.clear();
        self.now.store(millis, Ordering::Relaxed);
    }
    fn inject_press(&self, button: Key) {
        self.pressed.store(button as u8 + 1, Ordering::Relaxed);
    }
    fn inject_release(&self, _button: Key) {}
    fn inject_tap(&self, point: Point) {
        self.at(point);
        self.tapped.store(true, Ordering::Relaxed);
    }
    fn inject_swipe(&self, _direction: SwipeDir) {}
}

impl Surface for Finger {
    fn screen_size(&self) -> Size {
        FAKE.screen_size()
    }
    fn clear(&self) {
        FAKE.clear()
    }
    fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle) {
        FAKE.draw_text(origin, text, font, style)
    }
    fn fill_rect(&self, rect: Rect, black: bool) {
        FAKE.fill_rect(rect, black)
    }
    fn stroke_rect(&self, rect: Rect) {
        FAKE.stroke_rect(rect)
    }
    fn draw_line(&self, from: Point, to: Point) {
        FAKE.draw_line(from, to)
    }
    fn fill_rect_dither(&self, rect: Rect, light: bool) {
        FAKE.fill_rect_dither(rect, light)
    }
    fn scrim(&self, rect: Rect) {
        FAKE.scrim(rect)
    }
    fn set_clip(&self, rect: Option<Rect>) {
        FAKE.set_clip(rect)
    }
    fn draw_image(&self, origin: Point, data: &[u8], size: Size) {
        FAKE.draw_image(origin, data, size)
    }
    fn draw_icon(&self, origin: Point, icon: IconRef) {
        FAKE.draw_icon(origin, icon)
    }
    fn icon_size(&self, icon: IconRef) -> i32 {
        FAKE.icon_size(icon)
    }
}

impl TextMetrics for Finger {
    fn font(&self, role: FontRole) -> FontId {
        FAKE.font(role)
    }
    fn text_width(&self, font: FontId, text: &str, style: FontStyle) -> i32 {
        FAKE.text_width(font, text, style)
    }
    fn line_height(&self, font: FontId) -> i32 {
        FAKE.line_height(font)
    }
}

impl Chrome for Finger {
    fn metric(&self, metric: ThemeMetric) -> i32 {
        FAKE.metric(metric)
    }
    fn draw_header(&self, title: Option<&str>, subtitle: Option<&str>) {
        FAKE.draw_header(title, subtitle)
    }
    fn draw_sub_header(&self, rect: Rect, label: &str, right_label: Option<&str>) {
        FAKE.draw_sub_header(rect, label, right_label)
    }
    fn draw_button_hints(&self, back: &Hint, confirm: &Hint, previous: &Hint, next: &Hint) {
        FAKE.draw_button_hints(back, confirm, previous, next)
    }
    fn draw_progress_bar(&self, rect: Rect, current: u32, total: u32) {
        FAKE.draw_progress_bar(rect, current, total)
    }
    fn draw_slider(&self, rect: Rect, value: i32, max: i32, state: ControlState) {
        FAKE.draw_slider(rect, value, max, state)
    }
    fn draw_scroll_indicator(&self, rect: Rect, content: i32, visible: i32, offset: i32) {
        FAKE.draw_scroll_indicator(rect, content, visible, offset)
    }
    fn draw_list<'a>(
        &self,
        rect: Rect,
        rows: usize,
        selected: i32,
        row: &dyn Fn(usize, RowField) -> Option<&'a str>,
    ) {
        FAKE.draw_list(rect, rows, selected, row)
    }
    fn draw_option_popup<'a>(
        &self,
        title: &str,
        options: &dyn Fn(usize) -> Option<&'a str>,
        count: usize,
        selected: i32,
    ) {
        FAKE.draw_option_popup(title, options, count, selected)
    }
    fn option_popup_row_rect<'a>(
        &self,
        title: &str,
        options: &dyn Fn(usize) -> Option<&'a str>,
        count: usize,
        index: usize,
    ) -> Option<Rect> {
        FAKE.option_popup_row_rect(title, options, count, index)
    }
    fn request_update(&self) {
        FAKE.request_update()
    }
}

/// Nothing at all, for the throwaway `Ui` that installs the host.
struct Blank;

impl Screen for Blank {
    type Message = ();
    fn body(&self) -> impl View<()> {
        Text::new("")
    }
    fn update(&mut self, _message: ()) {}
}

static SERIAL: Mutex<()> = Mutex::new(());

/// Installs `FINGER` and holds the lock the rest of the test runs under: the
/// host and the navigator are both process-wide.
fn finger() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    drop(Ui::new(Blank, &FINGER));
    FINGER.clear();
    FINGER.keys.store(true, Ordering::Relaxed);
    testing::reset();
    guard
}

/// Every message a screen was handed, in order.
type Log<M> = Rc<RefCell<Vec<M>>>;

// -- long press ----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Open,
    Menu,
}

/// One label that opens on a tap and offers a menu on a hold.
struct Library {
    log: Log<Row>,
}

impl Screen for Library {
    type Message = Row;

    fn body(&self) -> impl View<Row> {
        // A hold-only region over a tappable label: the tap resolves to the
        // label inside, the hold to the region around it.
        vstack![0;
            Text::new("Middlemarch").on_tap(Row::Open).on_tap(Row::Menu)
                .accepting(InputMask::LONG_PRESS),
        ]
    }

    fn update(&mut self, message: Row) {
        self.log.borrow_mut().push(message);
    }
}

/// Well inside the label, which sits at the top-left corner.
const ON_LABEL: Point = Point { x: 4, y: 4 };

fn library() -> (App, Log<Row>) {
    let log = Log::default();
    let mut app = App::new(Library { log: log.clone() });
    app.render();
    (app, log)
}

/// Held past the threshold, the hold fires once, while the finger is still
/// down, and the release that ends it fires nothing.
#[cfg(feature = "touch")]
#[test]
fn a_long_press_fires_once_and_its_release_is_not_a_tap() {
    let _guard = finger();
    let (mut app, log) = library();

    for millis in (1000..=1400).step_by(100) {
        frame(&mut app, millis, held(ON_LABEL));
    }
    assert!(log.borrow().is_empty(), "400 ms is not a long press yet");

    frame(&mut app, 1500, held(ON_LABEL));
    assert_eq!(*log.borrow(), [Row::Menu], "500 ms is");

    frame(&mut app, 1600, held(ON_LABEL));
    frame(&mut app, 1700, lifted(ON_LABEL));
    assert_eq!(
        *log.borrow(),
        [Row::Menu],
        "and neither holding on nor lifting adds anything"
    );

    frame(&mut app, 2000, lifted(ON_LABEL));
    assert_eq!(
        *log.borrow(),
        [Row::Menu, Row::Open],
        "the next quick tap is an ordinary tap"
    );
}

/// A press released under the threshold is a tap, and only a tap.
#[cfg(feature = "touch")]
#[test]
fn a_quick_press_is_still_a_tap() {
    let _guard = finger();
    let (mut app, log) = library();

    frame(&mut app, 1000, held(ON_LABEL));
    frame(&mut app, 1300, held(ON_LABEL));
    frame(&mut app, 1450, lifted(ON_LABEL));

    assert_eq!(*log.borrow(), [Row::Open]);
}

/// `on_long_press` sends its message for a tap and for a hold, and one press
/// sends it once.
#[cfg(feature = "touch")]
#[test]
fn on_long_press_answers_a_hold_as_well_as_a_tap() {
    let _guard = finger();
    let log = Log::default();

    struct Single {
        log: Log<Row>,
    }
    impl Screen for Single {
        type Message = Row;
        fn body(&self) -> impl View<Row> {
            vstack![0; Text::new("Middlemarch").on_long_press(Row::Menu)]
        }
        fn update(&mut self, message: Row) {
            self.log.borrow_mut().push(message);
        }
    }

    let mut app = App::new(Single { log: log.clone() });
    app.render();

    frame(&mut app, 1000, held(ON_LABEL));
    frame(&mut app, 1500, held(ON_LABEL));
    frame(&mut app, 1550, lifted(ON_LABEL));
    assert_eq!(*log.borrow(), [Row::Menu], "the hold, and not its release");

    frame(&mut app, 2000, lifted(ON_LABEL));
    assert_eq!(*log.borrow(), [Row::Menu, Row::Menu], "and a tap");
}

/// A loop blinded by a slow refresh does not credit the gap to the hold.
#[cfg(feature = "touch")]
#[test]
fn a_blind_gap_does_not_count_towards_a_hold() {
    let _guard = finger();
    let (mut app, log) = library();

    frame(&mut app, 1000, held(ON_LABEL));
    frame(&mut app, 1700, held(ON_LABEL));
    assert!(
        log.borrow().is_empty(),
        "the 700 ms nobody saw re-arms the hold"
    );

    frame(&mut app, 2100, held(ON_LABEL));
    assert!(log.borrow().is_empty());
    frame(&mut app, 2200, held(ON_LABEL));
    assert_eq!(
        *log.borrow(),
        [Row::Menu],
        "500 ms of it seen, and it fires"
    );
}

/// A finger that slid off the control before the threshold fires nothing.
#[test]
fn a_finger_that_slid_off_does_not_long_press() {
    let _guard = finger();
    let (mut app, log) = library();
    let away = Point::new(testing::SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1);

    frame(&mut app, 1000, held(ON_LABEL));
    frame(&mut app, 1300, held(away));
    frame(&mut app, 1600, held(away));

    assert!(log.borrow().is_empty());
}

/// A component of its own that answers a long press: its body asks for one,
/// and that is all.
#[cfg(feature = "touch")]
struct OwnHold;

#[cfg(feature = "touch")]
impl xpui::View<Row> for OwnHold {
    fn body(self) -> impl View<Row> {
        Text::new("Middlemarch")
            .frame(NATURAL.width(100).height(40))
            .on_long_press(Row::Menu)
    }
}

/// A screen of one view, built by `body`.
struct Holding {
    log: Log<Row>,
    body: fn() -> xpui::AnyView<'static, Row>,
}

impl Screen for Holding {
    type Message = Row;
    fn body(&self) -> impl View<Row> {
        vstack![0; (self.body)()]
    }
    fn update(&mut self, message: Row) {
        self.log.borrow_mut().push(message);
    }
}

/// `body` held at the top-left for 500 ms, and not lifted: what the screen
/// was sent.
fn held_on(body: fn() -> xpui::AnyView<'static, Row>) -> Vec<Row> {
    let log = Log::default();
    let mut app = App::new(Holding {
        log: log.clone(),
        body,
    });
    app.render();
    for millis in (1000..=1500).step_by(100) {
        frame(&mut app, millis, held(ON_LABEL));
    }
    log.take()
}

/// A component of its own whose body asks for a long press is held like
/// any `on_long_press`.
#[cfg(feature = "touch")]
#[test]
fn a_component_of_its_own_that_asks_for_a_long_press_is_long_pressed() {
    let _guard = finger();
    assert_eq!(held_on(|| OwnHold.boxed()), [Row::Menu]);
}

/// A long press inside a mapped component reaches the screen: the parent
/// watches for what its child watched for.
#[cfg(feature = "touch")]
#[test]
fn a_long_press_inside_a_mapped_component_reaches_the_screen() {
    let _guard = finger();
    fn mapped() -> xpui::AnyView<'static, Row> {
        let inner = Text::new("Middlemarch").on_long_press(());
        inner.map(|()| Row::Menu).boxed()
    }
    assert_eq!(held_on(mapped), [Row::Menu]);
}

/// A tree that declares no long press never times a hold: only a tap's
/// release would act.
#[test]
fn a_hold_on_a_tree_with_no_long_press_is_not_a_long_press() {
    let _guard = finger();
    assert_eq!(
        held_on(|| Text::new("Middlemarch").on_tap(Row::Open).boxed()),
        []
    );
}

// -- a tap outside a dialog ----------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(feature = "touch")]
enum Pick {
    Chose(usize),
    Dismiss,
    Background,
}

#[cfg(feature = "touch")]
const FACES: [&str; 2] = ["Serif", "Sans"];

#[cfg(feature = "touch")]
struct Picking {
    dismissable: bool,
    log: Log<Pick>,
}

#[cfg(feature = "touch")]
impl Screen for Picking {
    type Message = Pick;

    fn body(&self) -> impl View<Pick> {
        let dialog = Modal::picker("Typeface", FACES).on_select(Pick::Chose);
        let dialog = if self.dismissable {
            dialog.on_dismiss(Pick::Dismiss)
        } else {
            dialog
        };
        NavigationScreen::new(List::new().push(ListRow::new("Typeface").on_tap(Pick::Chose(9))))
            .cover(dialog)
    }

    fn update(&mut self, message: Pick) {
        self.log.borrow_mut().push(message);
    }

    fn on_background_tap(&self, _point: Point) -> Option<Pick> {
        Some(Pick::Background)
    }
}

#[cfg(feature = "touch")]
fn picking(dismissable: bool) -> (App, Log<Pick>) {
    let log = Log::default();
    let mut app = App::new(Picking {
        dismissable,
        log: log.clone(),
    });
    app.render();
    (app, log)
}

/// The bottom-left corner of the panel, which no option row reaches.
#[cfg(feature = "touch")]
const OUTSIDE: Point = Point {
    x: 1,
    y: SCREEN_HEIGHT - 1,
};

/// The middle of the second option.
#[cfg(feature = "touch")]
fn second_option() -> Point {
    let rect = Theme::option_popup_row_rect("Typeface", &|index| FACES.get(index).copied(), 2, 1)
        .expect("the fake lays the dialog out");
    Point::new(rect.x() + rect.width() / 2, rect.y() + rect.height() / 2)
}

/// Outside the options, the dialog's own dismissal is sent, and the screen's
/// background tap is not asked. On an option, the option is chosen.
#[cfg(feature = "touch")]
#[test]
fn a_tap_outside_a_dismissable_dialog_dismisses_it() {
    let _guard = finger();
    let (mut app, log) = picking(true);

    frame(&mut app, 100, lifted(OUTSIDE));
    frame(&mut app, 200, lifted(second_option()));

    assert_eq!(*log.borrow(), [Pick::Dismiss, Pick::Chose(1)]);
}

/// A dialog with no `on_dismiss` leaves the outside tap to the screen, as
/// before.
#[cfg(feature = "touch")]
#[test]
fn without_on_dismiss_an_outside_tap_still_reaches_the_screen() {
    let _guard = finger();
    let (mut app, log) = picking(false);

    frame(&mut app, 100, lifted(OUTSIDE));

    assert_eq!(*log.borrow(), [Pick::Background]);
}

// -- the gestures ------------------------------------------------------------

/// Counts what reaches it, and claims Back only if asked.
struct Page {
    claims_back: bool,
    backs: Rc<Cell<u32>>,
}

impl Screen for Page {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(vstack![0; Text::new("page")])
    }

    fn update(&mut self, _message: ()) {}

    fn on_key(&self, key: Key) -> Option<()> {
        if key == Key::Back {
            self.backs.set(self.backs.get() + 1);
        }
        (self.claims_back && key == Key::Back).then_some(())
    }
}

fn page(claims_back: bool) -> (Page, Rc<Cell<u32>>) {
    let backs = Rc::new(Cell::new(0));
    (
        Page {
            claims_back,
            backs: backs.clone(),
        },
        backs,
    )
}

#[cfg(feature = "touch")]
fn gesture_back(finger: &Finger) {
    finger.back.store(true, Ordering::Relaxed);
}

fn gesture_home(finger: &Finger) {
    finger.home.store(true, Ordering::Relaxed);
}

/// The back gesture is offered to the screen as Back, and unclaimed it
/// finishes the screen.
#[cfg(feature = "touch")]
#[test]
fn the_back_gesture_is_back() {
    let _guard = finger();
    let (root, _) = page(false);
    let (claiming, claimed) = page(true);
    let (plain, offered) = page(false);
    let mut app = App::new(root);
    app.push(claiming);
    app.push(plain);
    app.render();

    frame(&mut app, 100, gesture_back);
    assert_eq!(offered.get(), 1, "offered to on_key");
    assert_eq!(app.depth(), 2, "and, unclaimed, it finished the screen");

    frame(&mut app, 200, gesture_back);
    assert_eq!(claimed.get(), 1);
    assert_eq!(
        app.depth(),
        2,
        "a screen claiming Back keeps the gesture too"
    );
}

/// The back gesture closes a dialog, as the key does.
#[cfg(feature = "touch")]
#[test]
fn the_back_gesture_dismisses_a_dialog() {
    let _guard = finger();
    let (mut app, log) = picking(true);

    frame(&mut app, 100, gesture_back);

    assert_eq!(*log.borrow(), [Pick::Dismiss]);
    assert_eq!(app.depth(), 1);
}

/// `tick` reads the home gesture itself, so a host need not call anything.
#[test]
fn tick_unwinds_on_the_home_gesture() {
    let _guard = finger();
    let mut app = App::new(page(false).0);
    app.push(page(false).0);
    app.push(page(false).0);
    app.render();

    frame(&mut app, 100, gesture_home);

    assert_eq!(app.depth(), 1);
    assert!(app.is_running());
}

/// A drop-down that claims the home gesture by finishing itself.
struct DropDown {
    claims: Rc<Cell<u32>>,
}

impl Screen for DropDown {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Text::new("Frontlight")
    }

    fn update(&mut self, _message: ()) {}

    fn is_overlay(&self) -> bool {
        true
    }

    fn handle_home_gesture(&mut self) -> bool {
        self.claims.set(self.claims.get() + 1);
        dismiss();
        true
    }
}

fn under_a_drop_down() -> (App, Rc<Cell<u32>>) {
    let claims = Rc::new(Cell::new(0));
    let mut app = App::new(page(false).0);
    app.push(page(false).0);
    app.push(DropDown {
        claims: claims.clone(),
    });
    app.render();
    (app, claims)
}

/// A host that still calls `home_gesture` after `tick`, for the gesture `tick`
/// already handled, does not unwind a second time.
#[test]
fn a_host_calling_home_gesture_after_tick_is_not_acted_on_twice() {
    let _guard = finger();
    let (mut app, claims) = under_a_drop_down();

    FINGER.now.store(100, Ordering::Relaxed);
    gesture_home(&FINGER);
    app.tick();
    app.home_gesture();
    FINGER.clear();

    assert_eq!(claims.get(), 1, "the drop-down was offered it once");
    assert_eq!(app.depth(), 2, "and only the drop-down closed");

    // The guard lasts one frame: the next gesture is acted on.
    frame(&mut app, 200, gesture_home);
    assert_eq!(app.depth(), 1);
}

/// And one that calls it before `tick` is not acted on twice either.
#[test]
fn a_host_calling_home_gesture_before_tick_is_not_acted_on_twice() {
    let _guard = finger();
    let (mut app, claims) = under_a_drop_down();

    FINGER.now.store(100, Ordering::Relaxed);
    gesture_home(&FINGER);
    app.home_gesture();
    app.tick();
    FINGER.clear();

    assert_eq!(claims.get(), 1, "the drop-down was offered it once");
    assert_eq!(app.depth(), 2);
}

// -- the back button -----------------------------------------------------------

/// A back button alone, counting the messages that reach it.
#[cfg(feature = "touch")]
struct Pushed {
    log: Log<u8>,
}

#[cfg(feature = "touch")]
impl Screen for Pushed {
    type Message = u8;

    fn body(&self) -> impl View<u8> {
        vstack![0; BackButton::new("Shelf")]
    }

    fn update(&mut self, message: u8) {
        self.log.borrow_mut().push(message);
    }
}

/// A tap on the back button finishes the screen, as the key would, and
/// sends the screen nothing.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_the_back_button_finishes_the_screen() {
    let _guard = finger();
    let (root, _) = page(false);
    let log = Log::default();
    let mut app = App::new(root);
    app.push(Pushed { log: log.clone() });
    app.render();

    frame(&mut app, 100, lifted(Point::new(10, 10)));

    assert_eq!(app.depth(), 1, "the pushed screen is gone");
    assert!(log.borrow().is_empty());
}

// -- a tab bar drawn for a finger ----------------------------------------------

/// Two books over three tabs, the first showing.
#[cfg(feature = "touch")]
struct Tabs {
    log: Log<u8>,
}

#[cfg(feature = "touch")]
impl Screen for Tabs {
    type Message = u8;

    fn body(&self) -> impl View<u8> {
        let books = List::new()
            .push(ListRow::new("Middlemarch").on_tap(0))
            .push(ListRow::new("Persuasion").on_tap(1));
        let tabs =
            ["Home", "Files", "Settings"].map(|title| xpui::Label::new(IconRef::new(1), title));
        let bar = xpui::TabBar::new(tabs, Some(0)).on_select(|index| 10 + index as u8);
        NavigationScreen::new(books).title("Shelf").footer(bar)
    }

    fn update(&mut self, message: u8) {
        self.log.borrow_mut().push(message);
    }
}

/// A point just inside the first glyph of `label`, as the last frame drew
/// it: a tab's small title is too short for `Ui::tap_text`, which wants a
/// finger's half.
#[cfg(feature = "touch")]
fn on_text(ui: &Ui<Finger>, label: &str) -> Point {
    let quoted = format!("\"{label}\"");
    let line = ui
        .frame()
        .iter()
        .map(|op| op.to_line())
        .find(|line| line.starts_with("text") && line.contains(&quoted))
        .expect("the label is on screen");
    let open = line.find('(').expect("a text's origin");
    let (x, y) = line[open + 1..line.find(')').expect("closed")]
        .split_once(',')
        .expect("x and y");
    Point::new(x.parse::<i32>().unwrap() + 2, y.parse::<i32>().unwrap() + 2)
}

/// Where each focus highlight the last frame drew starts, left and right: a
/// highlight is the one shape filled light grey.
#[cfg(feature = "touch")]
fn highlights(ui: &Ui<Finger>) -> Vec<(i32, i32)> {
    ui.frame()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("shape") && line.ends_with("fill light-grey"))
        .map(|line| {
            let open = line.find('(').expect("a shape's rectangle");
            let rect = &line[open + 1..line.find(')').expect("closed")];
            let (origin, size) = rect.split_once(' ').expect("origin and size");
            let left: i32 = origin.split(',').next().unwrap().parse().unwrap();
            let width: i32 = size.split('x').next().unwrap().parse().unwrap();
            (left, left + width)
        })
        .collect()
}

/// With keys and a touchscreen, as on an X4 Pro, a tap on a tab selects it,
/// then acts: the focus follows it, so Confirm opens it again and Right walks
/// on to the next tab.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_a_tab_brings_the_focus_on_a_board_with_keys() {
    let _guard = finger();
    let log = Log::default();
    let mut ui = Ui::new(Tabs { log: log.clone() }, &FINGER);
    ui.tap_at(on_text(&ui, "Files"));
    assert_eq!(*log.borrow(), [11], "the tap acts");
    let files = on_text(&ui, "Files");
    let marks = highlights(&ui);
    assert_eq!(marks.len(), 1, "one highlight, {marks:?}");
    assert!(
        (marks[0].0..marks[0].1).contains(&files.x),
        "behind the tab tapped: {marks:?}, the tab at {files:?}"
    );
    ui.press(Key::Confirm);
    ui.press(Key::Right);
    ui.press(Key::Confirm);
    assert_eq!(*log.borrow(), [11, 11, 12], "the keys go on from there");
}

/// On a touch-only board there is no highlight until a tap: then the tap
/// selects the tab, highlighted, before it acts, as with keys. Only a tap
/// brings it.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_a_tab_selects_it_on_a_touch_only_board() {
    let _guard = finger();
    FINGER.keys.store(false, Ordering::Relaxed);
    let log = Log::default();
    let mut ui = Ui::new(Tabs { log: log.clone() }, &FINGER);
    assert_eq!(highlights(&ui), [], "no highlight before a tap");
    ui.tap_at(on_text(&ui, "Files"));
    assert_eq!(*log.borrow(), [11], "the tap acts");
    let files = on_text(&ui, "Files");
    let marks = highlights(&ui);
    assert_eq!(marks.len(), 1, "one highlight, {marks:?}");
    assert!(
        (marks[0].0..marks[0].1).contains(&files.x),
        "behind the tab tapped: {marks:?}, the tab at {files:?}"
    );
    drop(ui);
    FINGER.keys.store(true, Ordering::Relaxed);
}

// -- a tap on nothing ----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Word;

/// One word to tap, and a hint shown as `mode` says.
struct Hinted {
    mode: HintMode,
    words: Log<Word>,
}

impl Screen for Hinted {
    type Message = Word;

    fn body(&self) -> impl View<Word> {
        NavigationScreen::new(vstack![0; Text::new("word").on_tap(Word)])
            .hint("Tap a word")
            .hint_mode(self.mode)
    }

    fn update(&mut self, message: Word) {
        self.words.borrow_mut().push(message);
    }
}

fn hinted(mode: HintMode) -> (App, Log<Word>) {
    let words = Log::default();
    let mut app = App::new(Hinted {
        mode,
        words: words.clone(),
    });
    app.render();
    (app, words)
}

/// One frame: whether it repainted, and whether that paint drew the hint.
fn painted(app: &mut App, millis: u32, input: impl FnOnce(&Finger)) -> (bool, bool) {
    let before = testing::ops_log().len();
    frame(app, millis, input);
    let ops = testing::ops_log();
    let new = &ops[before..];
    let hint = new.iter().any(|op| op.to_line().contains("\"Tap a word\""));
    (!new.is_empty(), hint)
}

/// Below the word and above the hint: nothing there.
const NOWHERE: Point = Point { x: 240, y: 400 };
/// On the word, the first line of the content.
#[cfg(feature = "touch")]
const ON_WORD: Point = Point { x: 20, y: 72 };

#[cfg(feature = "touch")]
const SHOWN: (bool, bool) = (true, true);
#[cfg(feature = "touch")]
const GONE: (bool, bool) = (true, false);
const UNTOUCHED: (bool, bool) = (false, false);

#[cfg(feature = "touch")]
#[test]
fn a_hint_shown_after_a_stray_tap_goes_at_the_next_tap() {
    let _guard = finger();
    let (mut app, words) = hinted(HintMode::AfterStrayTap);
    let first = testing::ops_log();
    assert!(!first.iter().any(|op| op.to_line().contains("Tap a word")));

    assert_eq!(
        painted(&mut app, 100, lifted(NOWHERE)),
        SHOWN,
        "a tap on nothing shows it"
    );
    assert_eq!(
        painted(&mut app, 200, lifted(NOWHERE)),
        UNTOUCHED,
        "a second one repaints nothing"
    );
    assert_eq!(
        painted(&mut app, 300, lifted(ON_WORD)),
        GONE,
        "the next real tap hides it"
    );
    assert_eq!(*words.borrow(), [Word]);
}

#[cfg(feature = "touch")]
#[test]
fn a_hint_shown_after_a_stray_tap_goes_at_the_next_key() {
    let _guard = finger();
    let (mut app, _) = hinted(HintMode::AfterStrayTap);
    assert_eq!(painted(&mut app, 100, lifted(NOWHERE)), SHOWN);
    let down = |finger: &Finger| finger.inject_press(Key::Down);
    assert_eq!(
        painted(&mut app, 200, down),
        GONE,
        "a key that moves nothing still hides it"
    );
}

#[cfg(feature = "touch")]
#[test]
fn a_hint_shown_after_a_stray_tap_goes_at_the_next_swipe() {
    let _guard = finger();
    let (mut app, _) = hinted(HintMode::AfterStrayTap);
    assert_eq!(painted(&mut app, 100, lifted(NOWHERE)), SHOWN);
    let up = |finger: &Finger| finger.swiped.store(true, Ordering::Relaxed);
    assert_eq!(painted(&mut app, 200, up), GONE);
}

/// A screen with no hint, pushed over one that waits for a stray tap.
#[cfg(feature = "touch")]
struct Plain;

#[cfg(feature = "touch")]
impl Screen for Plain {
    type Message = Word;

    fn body(&self) -> impl View<Word> {
        NavigationScreen::new(Text::new("plain"))
    }

    fn update(&mut self, _message: Word) {}
}

/// Only the screen that asked hears of a tap on nothing: not one it pushed,
/// and again once it is back on top.
#[cfg(feature = "touch")]
#[test]
fn a_stray_tap_is_noted_only_for_the_screen_that_asked() {
    let _guard = finger();
    let (mut app, _) = hinted(HintMode::AfterStrayTap);
    app.push(Plain);
    app.render();
    assert_eq!(
        painted(&mut app, 100, lifted(NOWHERE)),
        UNTOUCHED,
        "the pushed screen never asked"
    );
    let back = |finger: &Finger| finger.back.store(true, Ordering::Relaxed);
    painted(&mut app, 200, back);
    assert_eq!(painted(&mut app, 300, lifted(NOWHERE)), SHOWN);
}

/// A screen that did not ask is not repainted for a tap on nothing.
#[test]
fn a_stray_tap_costs_a_screen_that_did_not_ask_nothing() {
    let _guard = finger();
    let (mut app, _) = hinted(HintMode::Always);
    assert_eq!(
        painted(&mut app, 100, lifted(NOWHERE)),
        UNTOUCHED,
        "no repaint"
    );
}

// -- a tap selects, then acts --------------------------------------------------

#[cfg(feature = "touch")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chosen(u8);

/// Three rows 40 px tall; the row `opens` pushes a screen when picked.
#[cfg(feature = "touch")]
struct Shelf {
    picks: Log<Chosen>,
    opens: Option<u8>,
}

#[cfg(feature = "touch")]
impl Screen for Shelf {
    type Message = Chosen;

    fn body(&self) -> impl View<Chosen> {
        let row = |number: u8| {
            Text::new("row")
                .frame(NATURAL.width(200).height(40))
                .on_tap(Chosen(number))
                .focus_ring()
        };
        vstack![0; row(0), row(1), row(2)]
    }

    fn update(&mut self, message: Chosen) {
        self.picks.borrow_mut().push(message);
        if self.opens == Some(message.0) {
            xpui::present(Opened);
        }
    }
}

/// What a picked row opens.
#[cfg(feature = "touch")]
struct Opened;

#[cfg(feature = "touch")]
impl Screen for Opened {
    type Message = ();
    fn body(&self) -> impl View<()> {
        Text::new("opened")
    }
    fn update(&mut self, _message: ()) {}
}

#[cfg(feature = "touch")]
fn shelf(opens: Option<u8>) -> (App, Log<Chosen>) {
    let picks = Log::default();
    let mut app = App::new(Shelf {
        picks: picks.clone(),
        opens,
    });
    app.render();
    (app, picks)
}

/// A key press this frame.
#[cfg(feature = "touch")]
fn key(button: Key) -> impl FnOnce(&Finger) {
    move |finger| finger.inject_press(button)
}

/// On the third row, 80 px down: focus starts on the first.
#[cfg(feature = "touch")]
const ON_THIRD_ROW: Point = Point { x: 20, y: 100 };

/// The frame after a tap, with no input in it: a host runs one after a
/// frame that reached the panel.
#[cfg(feature = "touch")]
fn quiet(_finger: &Finger) {}

/// The highlights the last paint drew, from the draw log: a highlight is the
/// one shape filled light grey.
#[cfg(feature = "touch")]
fn highlights_drawn() -> Vec<String> {
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("shape") && line.ends_with("fill light-grey"))
        .collect()
}

/// One tap on a row focus is not on selects it, and the paint shows it;
/// the frame after, the row's message is sent. Focus stays on it: the keys
/// go on from the row the finger chose.
#[cfg(feature = "touch")]
#[test]
fn a_tap_selects_the_row_and_acts_in_one_tap() {
    let _guard = finger();
    let (mut app, picks) = shelf(None);

    frame(&mut app, 100, lifted(ON_THIRD_ROW));
    assert!(picks.borrow().is_empty(), "the selection is painted first");
    frame(&mut app, 116, quiet);
    assert_eq!(*picks.borrow(), [Chosen(2)], "then the one tap acts");

    frame(&mut app, 200, key(Key::Confirm));
    assert_eq!(
        *picks.borrow(),
        [Chosen(2), Chosen(2)],
        "and selects: Confirm acts on the row tapped"
    );
}

/// A tap on the row that already holds the focus, painted so, acts at once:
/// there is no selection to show first.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_the_selected_row_acts_at_once() {
    let _guard = finger();
    let (mut app, picks) = shelf(None);

    frame(&mut app, 100, lifted(Point::new(20, 20)));
    assert_eq!(*picks.borrow(), [Chosen(0)], "the first row was selected");
}

/// A tap that opens a screen shows its row selected, on the panel, before
/// the screen opens: the frame of the tap highlights the row tapped
/// and opens nothing, and the frame after opens it. On every board, keys or
/// none.
#[cfg(feature = "touch")]
#[test]
fn a_tap_that_opens_a_screen_paints_the_selection_first() {
    for keys in [true, false] {
        let _guard = finger();
        FINGER.keys.store(keys, Ordering::Relaxed);
        let (mut app, picks) = shelf(Some(2));

        testing::reset();
        frame(&mut app, 100, lifted(ON_THIRD_ROW));
        assert_eq!(app.depth(), 1, "nothing opened yet, keys: {keys}");
        assert_eq!(
            highlights_drawn(),
            ["shape       (0,80 200x40) rounded=6 fill light-grey"],
            "the third row highlighted on the panel, keys: {keys}"
        );

        frame(&mut app, 116, quiet);
        assert_eq!(app.depth(), 2, "then the tap opens it, keys: {keys}");
        assert_eq!(*picks.borrow(), [Chosen(2)]);
        FINGER.keys.store(true, Ordering::Relaxed);
    }
}

/// A tap that opens a screen leaves its row selected underneath, so Back
/// returns to the row the finger chose.
#[cfg(feature = "touch")]
#[test]
fn back_returns_to_the_row_a_tap_opened() {
    let _guard = finger();
    let (mut app, picks) = shelf(Some(2));

    frame(&mut app, 100, lifted(ON_THIRD_ROW));
    frame(&mut app, 116, quiet);
    assert_eq!(app.depth(), 2, "the tap opened a screen");

    frame(&mut app, 200, key(Key::Back));
    assert_eq!(app.depth(), 1, "Back closed it");

    frame(&mut app, 300, key(Key::Confirm));
    assert_eq!(
        *picks.borrow(),
        [Chosen(2), Chosen(2)],
        "focus is still on the row tapped"
    );
}

/// Three rows that open on a tap and offer a menu on a hold: a menu names
/// its row, `Chosen(10 + row)`.
#[cfg(feature = "touch")]
struct Held {
    picks: Log<Chosen>,
}

#[cfg(feature = "touch")]
impl Screen for Held {
    type Message = Chosen;

    fn body(&self) -> impl View<Chosen> {
        let row = |number: u8| {
            Text::new("row")
                .frame(NATURAL.width(200).height(40))
                .on_tap(Chosen(number))
                .focus_ring()
                .on_long_press(Chosen(10 + number))
                .accepting(InputMask::LONG_PRESS)
        };
        vstack![0; row(0), row(1), row(2)]
    }

    fn update(&mut self, message: Chosen) {
        self.picks.borrow_mut().push(message);
    }
}

/// A long press on a row focus is not on selects it first, as a tap does:
/// the frame it fires paints the row selected and sends nothing; the frame
/// after sends its menu, and the release that ends the hold sends nothing.
/// Focus stays on the row, so Confirm then acts on it.
#[cfg(feature = "touch")]
#[test]
fn a_long_press_selects_its_row_before_its_menu_opens() {
    let _guard = finger();
    let picks = Log::default();
    let mut app = App::new(Held {
        picks: picks.clone(),
    });
    app.render();

    for millis in (1000..=1400).step_by(100) {
        frame(&mut app, millis, held(ON_THIRD_ROW));
    }
    testing::reset();
    frame(&mut app, 1500, held(ON_THIRD_ROW));
    assert!(picks.borrow().is_empty(), "the selection is painted first");
    assert_eq!(
        highlights_drawn(),
        ["shape       (0,80 200x40) rounded=6 fill light-grey"],
        "the third row highlighted on the panel"
    );

    frame(&mut app, 1516, held(ON_THIRD_ROW));
    assert_eq!(*picks.borrow(), [Chosen(12)], "then its menu");
    frame(&mut app, 1600, lifted(ON_THIRD_ROW));
    assert_eq!(*picks.borrow(), [Chosen(12)], "and the release is no tap");

    frame(&mut app, 1700, key(Key::Confirm));
    assert_eq!(
        *picks.borrow(),
        [Chosen(12), Chosen(2)],
        "Confirm acts on it"
    );
}

/// A long press on the row that holds the focus opens its menu at once.
#[cfg(feature = "touch")]
#[test]
fn a_long_press_on_the_selected_row_opens_its_menu_at_once() {
    let _guard = finger();
    let picks = Log::default();
    let mut app = App::new(Held {
        picks: picks.clone(),
    });
    app.render();

    for millis in (1000..=1500).step_by(100) {
        frame(&mut app, millis, held(Point::new(20, 20)));
    }
    assert_eq!(*picks.borrow(), [Chosen(10)]);
}

// -- a tap through a popup -----------------------------------------------------

/// Six rows on a screen, under a popup while `popup` holds (`NavigationScreen::popup`);
/// a pick also shows one at once (`Popup::show`) when `shows`.
#[cfg(feature = "touch")]
struct Busy {
    picks: Log<Chosen>,
    popup: bool,
    shows: bool,
}

#[cfg(feature = "touch")]
impl Screen for Busy {
    type Message = Chosen;

    fn body(&self) -> impl View<Chosen> {
        let row = |number: u8| {
            Text::new("row")
                .frame(NATURAL.width(440).height(40))
                .on_tap(Chosen(number))
        };
        let rows = vstack![0; row(0), row(1), row(2), row(3), row(4), row(5)];
        NavigationScreen::new(rows).popup(self.popup.then(|| Popup::new("Working")))
    }

    fn update(&mut self, message: Chosen) {
        self.picks.borrow_mut().push(message);
        if self.shows {
            Popup::new("Opening").show().hide();
        }
    }
}

/// Where the popup sits: its middle, on whichever row is under it.
#[cfg(feature = "touch")]
fn on_the_popup() -> Point {
    let (_, sized) = busy(true, false);
    drop(sized);
    let rim = testing::ops_log()
        .into_iter()
        .rev()
        .find_map(|op| match op {
            testing::DrawOp::Shape {
                rect,
                ink: xpui::Ink::White,
                stroke: None,
                ..
            } => Some(rect),
            _ => None,
        });
    let rim = rim.expect("the popup was drawn");
    Point::new(rim.x() + rim.width() / 2, rim.y() + rim.height() / 2)
}

#[cfg(feature = "touch")]
fn busy(popup: bool, shows: bool) -> (App, Log<Chosen>) {
    let picks = Log::default();
    testing::reset();
    let mut app = App::new(Busy {
        picks: picks.clone(),
        popup,
        shows,
    });
    app.render();
    (app, picks)
}

/// The rows a tap on `point` and then Confirm pick, on a screen with or
/// without a popup.
#[cfg(feature = "touch")]
fn picked_through(point: Point, popup: bool, shows: bool) -> Vec<Chosen> {
    let (mut app, picks) = busy(popup, shows);
    frame(&mut app, 100, lifted(point));
    frame(&mut app, 200, key(Key::Confirm));
    frame(&mut app, 300, lifted(point));
    picks.take()
}

/// A popup takes no input: a tap on it selects the row under it, and
/// Confirm, then a second tap, act on that row, exactly as with no popup,
/// whether it is part of the screen or was shown at once by the last pick.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_a_popup_selects_and_acts_on_the_row_under_it() {
    let _guard = finger();
    let point = on_the_popup();
    let plain = picked_through(point, false, false);
    assert_eq!(plain.len(), 2, "{plain:?}");
    assert!(plain.iter().all(|row| *row == plain[0]), "{plain:?}");
    assert_ne!(plain[0], Chosen(0), "a row focus was not on");
    assert_eq!(
        picked_through(point, true, false),
        plain,
        "under a screen's popup"
    );
    assert_eq!(
        picked_through(point, false, true),
        plain,
        "after one shown at once"
    );
}

/// Six rows under a popup with a Cancel button that sends `Chosen(9)`.
#[cfg(feature = "touch")]
struct Cancellable {
    picks: Log<Chosen>,
}

#[cfg(feature = "touch")]
impl Screen for Cancellable {
    type Message = Chosen;

    fn body(&self) -> impl View<Chosen> {
        let row = |number: u8| {
            Text::new("row")
                .frame(NATURAL.width(440).height(40))
                .on_tap(Chosen(number))
        };
        let rows = vstack![0; row(0), row(1), row(2), row(3), row(4), row(5)];
        let popup = Popup::new("Working").cancel("Cancel", Chosen(9));
        NavigationScreen::new(rows).popup(Some(popup))
    }

    fn update(&mut self, message: Chosen) {
        self.picks.borrow_mut().push(message);
    }
}

/// A popup with a Cancel button takes the screen's input, as a dialog does:
/// one tap on the button sends its message, with keys or without, and a
/// stray tap outside it, on a row the popup does not cover, does nothing;
/// no row is ever picked.
#[cfg(feature = "touch")]
#[test]
fn a_popup_with_a_cancel_button_takes_its_tap_and_no_stray_one() {
    for keys in [true, false] {
        let _guard = finger();
        FINGER.keys.store(keys, Ordering::Relaxed);
        let picks = Log::default();
        let mut app = App::new(Cancellable {
            picks: picks.clone(),
        });
        app.render();
        // On the button's label, which its capsule is round.
        let label = testing::ops_log().into_iter().find_map(|op| match op {
            testing::DrawOp::Text { origin, text, .. } if text == "Cancel" => Some(origin),
            _ => None,
        });
        let label = label.expect("the button was drawn");
        frame(&mut app, 100, lifted(ON_THIRD_ROW));
        frame(&mut app, 200, lifted(Point::new(label.x + 4, label.y + 4)));
        assert_eq!(picks.take(), [Chosen(9)], "keys: {keys}");
    }
}

/// Back in the same frame as a stray tap still sends the popup's Cancel:
/// the tap does nothing, and the frame's keys run as in any other.
#[cfg(feature = "touch")]
#[test]
fn back_with_a_stray_tap_in_its_frame_still_cancels_the_popup() {
    let _guard = finger();
    let picks = Log::default();
    let mut app = App::new(Cancellable {
        picks: picks.clone(),
    });
    app.render();
    frame(&mut app, 100, |finger| {
        lifted(ON_THIRD_ROW)(finger);
        finger.pressed.store(Key::Back as u8 + 1, Ordering::Relaxed);
    });
    assert_eq!(
        picks.take(),
        [Chosen(9)],
        "Back cancels; the tap picks no row"
    );
}

// -- the bar's targets ---------------------------------------------------------

/// A pushed screen titled "Shelf", with one toolbar button that counts taps.
#[cfg(feature = "touch")]
struct Toolbar {
    adds: Rc<Cell<u32>>,
}

#[cfg(feature = "touch")]
impl Screen for Toolbar {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(Text::new("books"))
            .title("Shelf")
            .toolbar([BarButton::help(())])
    }

    fn update(&mut self, _message: ()) {
        self.adds.set(self.adds.get() + 1);
    }
}

/// The fake's bar is 40 px tall, 8 px down, inside 16 px sides; its one
/// button, a 40 px square, sits at its right end: x 424 to 464.
#[cfg(feature = "touch")]
fn toolbar() -> (App, Rc<Cell<u32>>) {
    let adds = Rc::new(Cell::new(0));
    let (root, _) = page(false);
    let mut app = App::new(root);
    app.push(Toolbar { adds: adds.clone() });
    app.render();
    (app, adds)
}

/// On a touchscreen a toolbar button takes a tap anywhere in the bar's
/// strip: above the band, up to the panel's top edge, and below it, down to
/// the rule.
#[cfg(feature = "touch")]
#[test]
fn a_toolbar_button_takes_a_tap_across_the_bars_whole_height() {
    let _guard = finger();
    let (mut app, adds) = toolbar();

    frame(&mut app, 100, lifted(Point::new(444, 1)));
    assert_eq!(adds.get(), 1, "at the panel's top edge");

    frame(&mut app, 200, lifted(Point::new(462, 54)));
    assert_eq!(adds.get(), 2, "under the band, above the rule");

    frame(&mut app, 300, lifted(Point::new(444, 70)));
    assert_eq!(adds.get(), 2, "under the rule is the content's");
}

/// The way back reaches out to the panel's left edge, and up to its top.
#[cfg(feature = "touch")]
#[test]
fn the_way_back_takes_a_tap_at_the_panels_corner() {
    let _guard = finger();
    let (mut app, _) = toolbar();

    frame(&mut app, 100, lifted(Point::new(2, 2)));
    assert_eq!(app.depth(), 1, "the pushed screen is gone");
}

/// A pushed screen that asks before leaving while `dirty`: it claims Back.
#[cfg(feature = "touch")]
struct Guarded {
    dirty: bool,
    asked: Rc<Cell<u32>>,
}

#[cfg(feature = "touch")]
impl Screen for Guarded {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(Text::new("draft")).title("Edit")
    }

    fn on_key(&self, key: Key) -> Option<()> {
        (key == Key::Back && self.dirty).then_some(())
    }

    fn update(&mut self, _message: ()) {
        self.asked.set(self.asked.get() + 1);
    }
}

/// The arrow is the Back key drawn: a screen that claims Back hears a tap on
/// it, and stays; one that does not is left, as by the key.
#[cfg(feature = "touch")]
#[test]
fn a_tap_on_the_back_arrow_asks_the_screen_first() {
    let _guard = finger();
    for dirty in [true, false] {
        let asked = Rc::new(Cell::new(0));
        let (root, _) = page(false);
        let mut app = App::new(root);
        app.push(Guarded {
            dirty,
            asked: asked.clone(),
        });
        app.render();

        frame(&mut app, 100, lifted(Point::new(2, 2)));
        if dirty {
            assert_eq!(asked.get(), 1, "the screen heard the arrow as Back");
            assert_eq!(app.depth(), 2, "and it stays to ask");
        } else {
            assert_eq!(asked.get(), 0);
            assert_eq!(app.depth(), 1, "unclaimed, the arrow leaves");
        }
    }
}

// -- a swipe turns a page, and a tap after it ------------------------------------

/// Forty rows of 60 px in a scroll view, each sending its index.
#[cfg(feature = "touch")]
struct LongShelf {
    log: Log<usize>,
}

#[cfg(feature = "touch")]
impl Screen for LongShelf {
    type Message = usize;
    fn body(&self) -> impl View<usize> {
        let rows = (0..40).map(|row| {
            Modifiers::<usize>::frame(Text::new(format!("row {row}")), xpui::NATURAL.height(60))
                .on_tap(row)
        });
        xpui::ScrollView::new(xpui::VStack::new(0).extend(rows))
    }
    fn update(&mut self, message: usize) {
        self.log.borrow_mut().push(message);
    }
}

/// Where the last paint drew `words`.
#[cfg(feature = "touch")]
fn drawn_at(words: &str) -> i32 {
    testing::drawn_text()
        .into_iter()
        .rev()
        .find(|(_, _, text, _, _)| text == words)
        .map(|(_, y, _, _, _)| y)
        .expect("drawn")
}

/// A swipe up pages the scroll view by 760 px, and a tap then lands on the
/// row drawn under the finger, selecting it without scrolling the page back;
/// the frame after the paint that shows it, the row acts.
#[cfg(feature = "touch")]
#[test]
fn a_tap_after_a_swipe_hits_the_row_drawn_there() {
    let _guard = finger();
    let log = Log::default();
    let mut app = App::new(LongShelf { log: log.clone() });
    app.render();
    let top = drawn_at("row 0");

    frame(&mut app, 100, |finger| {
        finger.swiped.store(true, Ordering::Relaxed)
    });
    // Row 20 is 1,200 px down the content: at 440 on the page.
    let row = drawn_at("row 20");
    assert_eq!(row - top, 20 * 60 - 760, "the swipe paged the list");

    frame(&mut app, 200, lifted(Point::new(10, 440 + 30)));
    assert_eq!(drawn_at("row 20"), row, "selecting it kept the page");
    frame(&mut app, 216, quiet);
    assert_eq!(*log.borrow(), [20], "the tap hit the row drawn there");
}

// -- a control outside the scroll view -----------------------------------------

/// Forty rows in a scroll view 600 px tall, and under it, outside the view, a
/// footer button that asks to remove one: a dialog over the list.
#[cfg(feature = "touch")]
struct Footed {
    asking: bool,
}

#[cfg(feature = "touch")]
impl Screen for Footed {
    type Message = Option<usize>;
    fn body(&self) -> impl View<Option<usize>> {
        let rows = (0..40).map(|row| {
            Modifiers::<Option<usize>>::frame(
                Text::new(format!("row {row}")),
                xpui::NATURAL.height(60),
            )
            .on_tap(Some(row))
        });
        let list = Modifiers::<Option<usize>>::frame(
            xpui::ScrollView::new(xpui::VStack::new(0).extend(rows)),
            xpui::NATURAL.height(600),
        );
        let remove =
            Modifiers::<Option<usize>>::frame(Text::new("Remove"), xpui::NATURAL.height(60))
                .on_tap(None);
        vstack![0; list, remove].confirmation_dialog(
            self.asking,
            "Remove which?",
            ["row 0", "row 1"],
            Some,
            None,
        )
    }
    fn update(&mut self, message: Option<usize>) {
        self.asking = message.is_none() && !self.asking;
    }
}

/// Where the last paint drew `words`, if it did.
#[cfg(feature = "touch")]
fn drawn_where(words: &str) -> Option<i32> {
    testing::drawn_text()
        .into_iter()
        .rev()
        .find(|(_, _, text, _, _)| text == words)
        .map(|(_, y, _, _, _)| y)
}

/// A tap on a footer button outside the scroll view selects it and opens its
/// dialog, and the list stays where it was: only a control inside the view is
/// scrolled to. Keys or none.
#[cfg(feature = "touch")]
#[test]
fn a_footer_tap_that_opens_a_dialog_keeps_the_lists_offset() {
    for keys in [true, false] {
        let _guard = finger();
        FINGER.keys.store(keys, Ordering::Relaxed);
        let mut app = App::new(Footed { asking: false });
        app.render();
        let top = drawn_where("row 0");
        assert!(top.is_some(), "the list starts at its top");

        frame(&mut app, 100, lifted(Point::new(10, 600 + 30)));
        assert_eq!(drawn_where("row 0"), top, "selecting Remove, keys: {keys}");
        frame(&mut app, 116, quiet);
        let asked = testing::ops_log()
            .iter()
            .any(|op| op.to_line().starts_with("option_popup \"Remove which?\""));
        assert!(asked, "the dialog opened, keys: {keys}");
        assert_eq!(drawn_where("row 0"), top, "under the dialog, keys: {keys}");
        FINGER.keys.store(true, Ordering::Relaxed);
    }
}

// -- a grid: the screen keeps the cursor, a tapped cell acts a frame later -----

#[cfg(feature = "touch")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Play {
    Select(usize),
    Tapped(usize),
    Press(usize),
}

#[cfg(feature = "touch")]
/// The pattern `Grid::on_cell_tap` documents, as the games keep their boards:
/// the screen keeps the cursor and moves it by keys, a tap selects the cell,
/// and `tick` presses it on the next frame.
struct Board {
    cursor: usize,
    pending: Option<usize>,
    log: Log<Play>,
}

#[cfg(feature = "touch")]
impl Screen for Board {
    type Message = Play;

    fn body(&self) -> impl View<Play> {
        xpui::Grid::new(5, 25, |_| xpui::Rectangle::new())
            .square()
            .spacing(8, 8)
            .selection(Some(self.cursor))
            .mark_selection()
            .on_cell_tap(Play::Tapped)
            .frame(xpui::NATURAL.width(200).height(200))
    }

    fn on_key(&self, key: Key) -> Option<Play> {
        match key {
            Key::Confirm => Some(Play::Press(self.cursor)),
            Key::Up | Key::Down | Key::Left | Key::Right => {
                Some(Play::Select(xpui::grid::step(self.cursor, 25, 5, key)))
            }
            _ => None,
        }
    }

    fn tick(&self) -> Option<Play> {
        self.pending.map(Play::Press)
    }

    fn update(&mut self, message: Play) {
        self.log.borrow_mut().push(message);
        match message {
            Play::Select(index) => self.cursor = index,
            Play::Tapped(index) => (self.cursor, self.pending) = (index, Some(index)),
            Play::Press(_) => self.pending = None,
        }
    }
}

#[cfg(feature = "touch")]
#[test]
fn a_tapped_grid_cell_is_painted_selected_then_pressed_on_the_next_frame() {
    let _guard = finger();
    let log = Log::default();
    let mut app = App::new(Board {
        cursor: 0,
        pending: None,
        log: log.clone(),
    });
    app.render();

    frame(&mut app, 1000, |finger| finger.inject_press(Key::Down));
    frame(&mut app, 2000, |finger| finger.inject_press(Key::Confirm));
    assert_eq!(
        *log.borrow(),
        [Play::Select(1), Play::Press(1)],
        "keys act at once"
    );
    log.borrow_mut().clear();

    // Cell 12 is the centre: a 200 px board of 5 cells, 8 px apart.
    let before = testing::ops_log().len();
    frame(&mut app, 3000, lifted(Point::new(100, 100)));
    assert_eq!(*log.borrow(), [Play::Tapped(12)], "the tap only selects");
    assert!(
        testing::ops_log().len() > before,
        "the selected cell is painted"
    );
    frame(&mut app, 3100, |_| {});
    assert_eq!(
        *log.borrow(),
        [Play::Tapped(12), Play::Press(12)],
        "then the next frame presses"
    );
}
