//! Components reporting themselves, for tests (the `inspect` feature).
//!
//! A test reads what a screen shows by name: "the toggle Wi-Fi is on", "the
//! button New is prominent", rather than by pixels. Each visible component
//! reports its kind, its bounds, its label and its state as it renders, with
//! [`describe!`](crate::describe). The host decides what to do with it:
//! [`Surface::describe`](crate::host::Surface::describe) does nothing by
//! default, and the dessen backend hands it to the runner's `dsn_describe`.
//!
//! Without the feature the macro expands to nothing, its arguments included,
//! so a shipped app carries no byte of it. Layout-only views report nothing.

/// Reports a component for tests: `describe!(kind, rect, label, "key" => value, ...)`.
///
/// `kind` and every key are short lowercase words (`button`, `state`); `label`
/// and every value are `&str`. It calls
/// [`Renderer::describe`](crate::host::Renderer::describe) with the `inspect`
/// feature, and without it expands to nothing, its arguments included, so a
/// shipped build carries none of it. An app that draws a component itself
/// reports it the same way.
///
/// ```rust
/// # use xpui::{Point, Rect, Size};
/// xpui::testing::install();
/// let bounds = Rect { origin: Point::ORIGIN, size: Size::new(40, 20) };
/// xpui::describe!("gauge", bounds, "Battery", "level" => "72");
/// let read = xpui::testing::descriptions().pop().unwrap();
/// assert_eq!((read.kind.as_str(), read.prop("level")), ("gauge", Some("72")));
/// ```
#[cfg(feature = "inspect")]
#[macro_export]
macro_rules! describe {
    ($kind:expr, $rect:expr, $label:expr $(, $key:expr => $value:expr)* $(,)?) => {
        $crate::host::Renderer::describe($kind, $rect, $label, &[$(($key, $value)),*])
    };
}

/// Reports a component for tests (nothing: the `inspect` feature is off).
#[cfg(not(feature = "inspect"))]
#[macro_export]
macro_rules! describe {
    ($($anything:tt)*) => {};
}

/// A number as text without an allocator, for a report's values.
#[cfg(feature = "inspect")]
pub(crate) struct Num {
    buf: [u8; 12],
    start: usize,
}

#[cfg(feature = "inspect")]
impl Num {
    /// `value` in decimal.
    pub(crate) fn new(value: i32) -> Self {
        let mut buf = [0u8; 12];
        let mut at = buf.len();
        let mut rest = value.unsigned_abs();
        loop {
            at -= 1;
            buf[at] = b'0' + (rest % 10) as u8;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        if value < 0 {
            at -= 1;
            buf[at] = b'-';
        }
        Num { buf, start: at }
    }

    /// The digits.
    pub(crate) fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[self.start..]).unwrap_or("")
    }
}

/// The face `font` is, by role: `body`, `small`, `title` or `reader`.
///
/// `other` is one the host does not name. Where two roles share a face (a
/// host whose reading face is its interface face), the interface role wins.
#[cfg(feature = "inspect")]
pub(crate) fn font_name(font: crate::host::Font) -> &'static str {
    use crate::host::Font;
    let id = font.id();
    if id == Font::ui().id() {
        "body"
    } else if id == Font::ui_small().id() {
        "small"
    } else if id == Font::title().id() {
        "title"
    } else if id == Font::reader().id() {
        "reader"
    } else {
        "other"
    }
}

/// Whether `font` is bold, as `"yes"` or `"no"`.
#[cfg(feature = "inspect")]
pub(crate) fn bold(font: crate::host::Font) -> &'static str {
    yes(font.style() as u8 & crate::host::FontStyle::Bold as u8 != 0)
}

/// `"yes"` or `"no"`.
#[cfg(feature = "inspect")]
pub(crate) fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// Paints `paint` with every report inside it left out: a report that
/// stands for its whole view, its children's no longer reported.
#[cfg(feature = "inspect")]
pub(crate) fn silently(paint: impl FnOnce()) {
    let depth = silence::depth();
    silence::set_depth(depth.saturating_add(1));
    paint();
    silence::set_depth(depth);
}

/// Whether a report now would be left out, inside [`silently`].
#[cfg(feature = "inspect")]
pub(crate) fn silenced() -> bool {
    silence::depth() > 0
}

/// How deep in [`silently`] painting is, on a device: one thread, load and
/// store only.
#[cfg(all(
    feature = "inspect",
    not(all(any(test, feature = "testing"), not(target_os = "none")))
))]
mod silence {
    use core::sync::atomic::{AtomicU8, Ordering};

    static DEPTH: AtomicU8 = AtomicU8::new(0);

    pub(super) fn depth() -> u8 {
        DEPTH.load(Ordering::Relaxed)
    }

    pub(super) fn set_depth(depth: u8) {
        DEPTH.store(depth, Ordering::Relaxed);
    }
}

/// **Thread-local under test**, as the clip stack is: cases run on parallel
/// threads, and one case's silence would hide another's reports.
#[cfg(all(
    feature = "inspect",
    any(test, feature = "testing"),
    not(target_os = "none")
))]
mod silence {
    use core::cell::Cell;

    thread_local! {
        static DEPTH: Cell<u8> = const { Cell::new(0) };
    }

    pub(super) fn depth() -> u8 {
        DEPTH.with(Cell::get)
    }

    pub(super) fn set_depth(depth: u8) {
        DEPTH.with(|cell| cell.set(depth));
    }
}

#[cfg(all(test, feature = "inspect"))]
mod tests;
