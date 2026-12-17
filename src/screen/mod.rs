//! Screens: the contract, the runtime that drives one, and the root views
//! that own a whole screen's chrome.

mod navigation;
mod overlay;

pub use navigation::{HintMode, NavigationScreen};
pub(crate) use navigation::{
    back_painted, bar_reach, content_area, link_back_arrow, link_network_sign,
};
pub use overlay::OverlayPanel;

use crate::geometry::Point;
use crate::host::{Key, SwipeDir};
use crate::view::View;

mod driver;
mod routing;
mod runtime;

pub use driver::Driver;
pub use runtime::Runtime;
pub(crate) use runtime::{Holds, Rules, Scrolls};

/// A page of the interface: its state, what it looks like, and how a message
/// changes it.
///
/// ```rust
/// # use xpui::{Reading, Screen, Slider, Toggle, View, vstack};
/// # struct Panel { on: bool, brightness: i32 }
/// #[derive(Clone, Copy)]
/// enum Msg { Toggle(bool), Brightness(i32) }
///
/// impl Screen for Panel {
///     type Message = Msg;
///
///     fn body(&self) -> impl View<Msg> {
///         vstack![12;
///             Toggle::new("Frontlight", self.on, "On", "Off").on_change(Msg::Toggle),
///             Slider::new(Reading { value: self.brightness, max: 100 }).on_change(Msg::Brightness),
///         ]
///     }
///
///     fn update(&mut self, message: Msg) {
///         match message {
///             // The state being moved to, so this is never `!self.on`.
///             Msg::Toggle(next) => self.on = next,
///             Msg::Brightness(v) => self.brightness = v,
///         }
///     }
/// }
/// ```
pub trait Screen {
    /// What this screen's controls send back.
    ///
    /// One enum per screen, matched exhaustively in [`update`](Screen::update).
    type Message: Clone;

    /// Describes the screen.
    ///
    /// What a screen shows is a function of its state alone. State changes
    /// only in [`update`](Screen::update) and the lifecycle hooks (`on_enter`,
    /// `on_cover`, `on_uncover`), so a body reads its fields and nothing else:
    /// no clock, no file, no device. Time arrives as a message from
    /// [`tick`](Screen::tick): read [`millis`](crate::millis) there or in
    /// `update`, never here. A `Cell` or `RefCell` the body writes through
    /// `&self` breaks the rule by the side door. Under `testing`, a tree that
    /// changes with no update between two builds panics.
    ///
    /// Called once per paint and once per frame that carries input. Built
    /// fresh rather than stored because `run_loop` and `render` may run on
    /// different tasks with no lock between them: a stored tree is one task
    /// walking what the other is replacing.
    fn body(&self) -> impl View<Self::Message>;

    /// Applies a message.
    ///
    /// The only place state changes; the runtime repaints afterwards, so no
    /// screen calls `request_update` itself.
    fn update(&mut self, message: Self::Message);

    /// A key, offered to the screen before the runtime applies its own meaning.
    ///
    /// Return a message to consume it.
    ///
    /// Consulted **first**, so a screen that wants Up/Down for something other
    /// than moving focus simply says so. Every [`Key`] is offered, the ones
    /// the runtime has no meaning for included, and the system back gesture
    /// arrives as [`Key::Back`]. Auto-repeat applies to whatever is claimed
    /// here.
    fn on_key(&self, key: Key) -> Option<Self::Message> {
        let _ = key;
        None
    }

    /// A swipe, offered to the screen before the runtime gives it its own meaning.
    ///
    /// Return a message to consume it.
    ///
    /// Consulted **first**, so a screen that pages on a swipe — a reader, say —
    /// simply claims it and the runtime does not move focus. Unclaimed, a
    /// vertical swipe turns a [`ScrollView`](crate::ScrollView)'s page, or,
    /// on a screen with nothing that scrolls, moves focus by one control.
    fn on_swipe(&self, direction: SwipeDir) -> Option<Self::Message> {
        let _ = direction;
        None
    }

    /// A touch that no control claimed.
    ///
    /// Return a message to consume it. A screen closing on a tap outside its
    /// content can use this; an [`OverlayPanel`] does the same with
    /// [`OverlayPanel::on_scrim_tap`], an ordinary interaction. Under a dialog
    /// given [`Modal::on_dismiss`](crate::Modal::on_dismiss), the dialog takes
    /// the tap and this is not asked.
    fn on_background_tap(&self, point: Point) -> Option<Self::Message> {
        let _ = point;
        None
    }

    /// Whether this screen paints over what is already on the panel, leaving
    /// it visible beneath.
    fn is_overlay(&self) -> bool {
        false
    }

    /// This screen's title, for a host that keeps a stack of them.
    ///
    /// `'static` because a host may hold it past this frame. A screen whose
    /// title is computed at run time — a file name — passes it to
    /// [`NavigationScreen::title`] inside `body()` instead, where no such
    /// constraint applies.
    ///
    /// Leaving it `None` while using a [`NavigationScreen`] with no explicit
    /// title of its own draws an **empty header band**, because that is
    /// literally what the screen asked for. Either give one here, or pass one
    /// to `NavigationScreen::title`. An [`OverlayPanel`] is the case where
    /// `None` is the right answer.
    fn title(&self) -> Option<&'static str> {
        None
    }

    /// A frame happened: return a message if something the screen waits on
    /// arrived.
    ///
    /// Called once per frame, before any input is considered: a countdown,
    /// an auto-refresh, a reply from the network, an action held back for a
    /// second press have nowhere else to notice. No argument on purpose; a
    /// screen that wants the time asks the clock. A message returned here
    /// goes to [`update`](Screen::update) like a tap's, and the screen is
    /// repainted, so a change of state never needs a repaint asked for.
    ///
    /// Return `Some` once per arrival: `update` clears what arrived, so the
    /// next frame returns `None`. Frames come at the backend's cadence: a
    /// firmware's loop runs one each turn; dessen has no timer, so a dessen
    /// app runs one per event and one straight after each that repainted, so
    /// a screen can show "Connecting" before `tick` hands over the call.
    fn tick(&self) -> Option<Self::Message> {
        None
    }

    /// The screen was pushed, before its first frame. A pop that shows it
    /// again calls [`on_uncover`](Screen::on_uncover) instead.
    fn on_enter(&mut self) {}

    /// A screen pushed over this one hides it: let go of what can be built
    /// again, such as a feed's page, so a stack many screens deep need not
    /// hold them all. An overlay hides nothing and does not cover; a screen
    /// replacing the one above changes nothing beneath. On a firmware that
    /// owns the stack itself (fui), only the firmware can say, and it does not.
    fn on_cover(&mut self) {}

    /// The screen over this one was popped and this one shows again: build
    /// what [`on_cover`](Screen::on_cover) let go, before the next frame.
    ///
    /// The popped screen is already dropped, so what it held is free.
    fn on_uncover(&mut self) {}

    /// The screen is being popped. A push that hides it calls
    /// [`on_cover`](Screen::on_cover) instead.
    fn on_exit(&mut self) {}

    /// The system home gesture, offered to the screen on top.
    ///
    /// Return `true` to consume it. An overlay does, finishing itself, so the
    /// gesture dismisses the overlay rather than every screen below it.
    /// [`App::tick`](crate::App::tick) reads the gesture from the host's input
    /// and offers it here; a host may also report one through
    /// [`App::home_gesture`](crate::App::home_gesture).
    fn handle_home_gesture(&mut self) -> bool {
        false
    }
}
