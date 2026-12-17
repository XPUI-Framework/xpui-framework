//! The input and the clock a [`Recorder`] passes through untouched.

use super::Recorder;
use crate::geometry::{Point, Rect};
use crate::host::{Clock, Host, InputSource, Key, SwipeDir};

impl<H: Host + 'static> InputSource for Recorder<H> {
    fn was_pressed(&self, button: Key) -> bool {
        self.inner.was_pressed(button)
    }

    fn is_pressed(&self, button: Key) -> bool {
        self.inner.is_pressed(button)
    }

    fn long_pressed(&self, button: Key) -> bool {
        self.inner.long_pressed(button)
    }

    fn double_pressed(&self, button: Key) -> bool {
        self.inner.double_pressed(button)
    }

    fn was_released(&self, button: Key) -> bool {
        self.inner.was_released(button)
    }

    fn has_touch(&self) -> bool {
        self.inner.has_touch()
    }

    fn tap(&self) -> Option<Point> {
        self.inner.tap()
    }

    fn touch_held(&self) -> Option<Point> {
        self.inner.touch_held()
    }

    fn touch_released(&self) -> bool {
        self.inner.touch_released()
    }

    fn swipe(&self) -> SwipeDir {
        self.inner.swipe()
    }

    fn was_back_gesture(&self) -> bool {
        self.inner.was_back_gesture()
    }

    fn was_home_gesture(&self) -> bool {
        self.inner.was_home_gesture()
    }

    fn has_left_right_keys(&self) -> bool {
        self.inner.has_left_right_keys()
    }

    fn has_keys(&self) -> bool {
        self.inner.has_keys()
    }

    fn has_touchscreen(&self) -> bool {
        self.inner.has_touchscreen()
    }

    fn swipe_moves_selection(&self) -> bool {
        self.inner.swipe_moves_selection()
    }

    /// Noted on its way through, as the fake notes it.
    fn back_button(&self, rect: Rect) {
        super::super::state::tell_back_button(rect);
        self.inner.back_button(rect);
    }
}

impl<H: Host + 'static> Clock for Recorder<H> {
    fn millis(&self) -> u32 {
        self.inner.millis()
    }
}
