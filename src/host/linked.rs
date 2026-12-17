//! The host as named functions, for a build that knows its one backend.
//!
//! Built with `--cfg xpui_static_host`, the framework keeps no pointer to its
//! host. Every host method becomes a function named after it,
//! `__xpui_host_1_<method>`, which the backend defines once with
//! [`link_host!`](crate::link_host), and [`current`](super::current) answers
//! with [`Linked`], which calls them. The linker then keeps exactly the methods
//! the firmware reaches. A host behind `&'static dyn Host` keeps every one:
//! its vtable names them all, so a method nothing calls still costs its code.
//!
//! The `1` in the names versions the signatures. Both sides are written by the
//! one table below, so they cannot disagree within a build; the number is for
//! two copies of this crate in one link, which would otherwise call each other
//! through mismatched signatures. Change a signature here, and the number goes
//! up with it.

use super::{Chrome, Clock, InputSource, Surface, TextMetrics};

/// The host of a `--cfg xpui_static_host` build: every call goes to the
/// function [`link_host!`](crate::link_host) defined for it.
pub(crate) struct Linked;

/// Writes the host's calls out of the table: the functions the backend
/// defines, and [`Linked`]'s methods calling them.
macro_rules! linked {
    ($(
        $host_trait:ident {
            $( $name:ident $(<$life:lifetime>)? ( $($arg:ident : $ty:ty),* ) $(-> $ret:ty)? ; )*
        }
    )*) => {
        mod defined {
            unsafe extern "Rust" {
                $($(
                    #[link_name = concat!("__xpui_host_1_", stringify!($name))]
                    pub(super) safe fn $name $(<$life>)? ($($arg: $ty),*) $(-> $ret)?;
                )*)*
            }
        }

        $(
            impl $host_trait for Linked {
                $(
                    #[inline(always)]
                    fn $name $(<$life>)? (&self, $($arg: $ty),*) $(-> $ret)? {
                        defined::$name($($arg),*)
                    }
                )*
                inspected!($host_trait);
            }
        )*
    };
}

/// [`Surface::describe`] for the `inspect` feature, which only a test build
/// has: one more linked call, defined by [`link_host!`](crate::link_host)
/// through `__xpui_link_describe!`. Without the feature it is neither declared
/// nor defined, and the trait's default (nothing) stands.
macro_rules! inspected {
    (Surface) => {
        #[cfg(feature = "inspect")]
        #[inline(always)]
        fn describe(&self, kind: &str, rect: crate::Rect, label: &str, props: &[(&str, &str)]) {
            describing::describe(kind, rect, label, props)
        }
    };
    ($other:ident) => {};
}

#[cfg(feature = "inspect")]
mod describing {
    unsafe extern "Rust" {
        #[link_name = "__xpui_host_1_describe"]
        pub(super) safe fn describe(
            kind: &str,
            rect: crate::Rect,
            label: &str,
            props: &[(&str, &str)],
        );
    }
}

crate::__xpui_host_calls!(linked);

/// The backend's half of the `inspect` call (see `inspected!`): defined when
/// this crate has the feature, nothing otherwise, so a backend never needs to
/// know which.
#[cfg(feature = "inspect")]
#[doc(hidden)]
#[macro_export]
macro_rules! __xpui_link_describe {
    ($host:expr) => {
        const _: () = {
            #[unsafe(export_name = "__xpui_host_1_describe")]
            fn describe(kind: &str, rect: $crate::Rect, label: &str, props: &[(&str, &str)]) {
                $crate::host::Surface::describe($host, kind, rect, label, props)
            }
        };
    };
}

/// The backend's half of the `inspect` call: nothing, without the feature.
#[cfg(not(feature = "inspect"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __xpui_link_describe {
    ($host:expr) => {};
}

/// The host's calls, one line each, for [`linked`] and for
/// [`link_host!`](crate::link_host) to write their halves from. The types are
/// spelled through `$crate` so the backend's half resolves them too.
#[doc(hidden)]
#[macro_export]
macro_rules! __xpui_host_calls {
    ($callback:path $(, $extra:tt)*) => {
        $callback! { $($extra)*
            Surface {
                screen_size() -> $crate::Size;
                clear();
                draw_text(origin: $crate::Point, text: &str, font: $crate::host::FontId, style: $crate::host::FontStyle);
                fill_rect(rect: $crate::Rect, black: bool);
                stroke_rect(rect: $crate::Rect);
                draw_line(from: $crate::Point, to: $crate::Point);
                fill_rect_dither(rect: $crate::Rect, light: bool);
                scrim(rect: $crate::Rect);
                set_clip(rect: Option<$crate::Rect>);
                draw_image(origin: $crate::Point, data: &[u8], size: $crate::Size);
                draw_icon(origin: $crate::Point, icon: $crate::host::IconRef);
                icon_size(icon: $crate::host::IconRef) -> i32;
                fill_shape(rect: $crate::Rect, shape: $crate::host::Shape, ink: $crate::host::Ink);
                stroke_shape(rect: $crate::Rect, shape: $crate::host::Shape, width: i32, ink: $crate::host::Ink);
                draw_thick_line(from: $crate::Point, to: $crate::Point, width: i32, ink: $crate::host::Ink);
                fill_triangle(a: $crate::Point, b: $crate::Point, c: $crate::Point, ink: $crate::host::Ink);
                draw_text_ink(origin: $crate::Point, text: &str, font: $crate::host::FontId, style: $crate::host::FontStyle, ink: $crate::host::Ink);
                refresh();
            }
            TextMetrics {
                font(role: $crate::host::FontRole) -> $crate::host::FontId;
                text_width(font: $crate::host::FontId, text: &str, style: $crate::host::FontStyle) -> i32;
                line_height(font: $crate::host::FontId) -> i32;
            }
            Chrome {
                metric(metric: $crate::host::ThemeMetric) -> i32;
                draw_header(title: Option<&str>, subtitle: Option<&str>);
                draw_sub_header(rect: $crate::Rect, label: &str, right_label: Option<&str>);
                draw_button_hints(back: &$crate::host::Hint, confirm: &$crate::host::Hint, previous: &$crate::host::Hint, next: &$crate::host::Hint);
                draw_progress_bar(rect: $crate::Rect, current: u32, total: u32);
                draw_slider(rect: $crate::Rect, value: i32, max: i32, state: $crate::host::ControlState);
                draw_scroll_indicator(rect: $crate::Rect, content: i32, visible: i32, offset: i32);
                draw_list<'a>(rect: $crate::Rect, rows: usize, selected: i32, row: &dyn Fn(usize, $crate::host::RowField) -> Option<&'a str>);
                draw_option_popup<'a>(title: &str, options: &dyn Fn(usize) -> Option<&'a str>, count: usize, selected: i32);
                option_popup_row_rect<'a>(title: &str, options: &dyn Fn(usize) -> Option<&'a str>, count: usize, index: usize) -> Option<$crate::Rect>;
                request_update();
            }
            InputSource {
                was_pressed(button: $crate::host::Key) -> bool;
                is_pressed(button: $crate::host::Key) -> bool;
                long_pressed(button: $crate::host::Key) -> bool;
                double_pressed(button: $crate::host::Key) -> bool;
                was_released(button: $crate::host::Key) -> bool;
                has_touch() -> bool;
                has_left_right_keys() -> bool;
                has_keys() -> bool;
                has_touchscreen() -> bool;
                tap() -> Option<$crate::Point>;
                touch_held() -> Option<$crate::Point>;
                touch_released() -> bool;
                swipe() -> $crate::host::SwipeDir;
                was_back_gesture() -> bool;
                was_home_gesture() -> bool;
                swipe_moves_selection() -> bool;
                back_button(rect: $crate::Rect);
            }
            Clock {
                millis() -> u32;
            }
        }
    };
}

/// Defines the host's calls for a `--cfg xpui_static_host` build, each
/// answered by the host `$host` evaluates to.
///
/// A backend invokes it once instead of calling
/// [`install`](crate::host::install) at startup. `$host` is an expression of
/// type `&'static T`, where `T` implements the five host traits; it is
/// evaluated on every call, so keep it to a `static` or a cheap accessor.
///
/// ```text
/// static BACKEND: MyBackend = MyBackend::new();
/// #[cfg(xpui_static_host)]
/// xpui::link_host!(&crate::BACKEND);
/// ```
#[macro_export]
macro_rules! link_host {
    ($host:expr) => {
        $crate::__xpui_host_calls!($crate::__xpui_define_host_calls, ($host));
        $crate::__xpui_link_describe!($host);
    };
}

/// The backend's half of [`link_host!`]: one exported function a call,
/// forwarding to the host's own method.
#[doc(hidden)]
#[macro_export]
macro_rules! __xpui_define_host_calls {
    (($host:expr) $(
        $host_trait:ident {
            $( $name:ident $(<$life:lifetime>)? ( $($arg:ident : $ty:ty),* ) $(-> $ret:ty)? ; )*
        }
    )*) => {
        const _: () = {
            $($(
                #[unsafe(export_name = concat!("__xpui_host_1_", stringify!($name)))]
                fn $name $(<$life>)? ($($arg: $ty),*) $(-> $ret)? {
                    $crate::host::$host_trait::$name($host, $($arg),*)
                }
            )*)*
        };
    };
}
