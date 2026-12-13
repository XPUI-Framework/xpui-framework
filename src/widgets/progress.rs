//! The themed bar a [`Linear`](crate::Linear) progress view draws.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::view::{Node, View};

/// Shows `current` out of `total`, drawn by the theme so it matches the
/// host's own.
///
/// Spans the width it is given; its height comes from the theme unless
/// [`ProgressView::height`](crate::ProgressView::height) says otherwise.
pub(crate) struct ProgressBar {
    current: u32,
    total: u32,
    height: Option<i32>,
    measured: Size,
}

impl ProgressBar {
    /// A bar at `current` out of `total`, `height` tall, or the theme's
    /// height when that is negative.
    ///
    /// A zero `total` draws nothing rather than dividing by zero, and nor
    /// does a bar left no width.
    pub(crate) fn new(current: u32, total: u32, height: i32) -> Self {
        ProgressBar {
            current,
            total,
            height: (height >= 0).then_some(height),
            measured: Size::ZERO,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for ProgressBar {}
impl<M> Node<M> for ProgressBar {
    fn measure(&mut self, available: Size) {
        let height = self
            .height
            .unwrap_or_else(|| Theme::metric(ThemeMetric::ProgressBarHeight));
        self.measured = Size::new(available.width, height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!("progress", Rect { origin, size: self.measured }, "",
            "value" => crate::host::inspect::Num::new(self.current as i32).as_str(),
            "total" => crate::host::inspect::Num::new(self.total as i32).as_str());
        if self.total == 0 || self.measured.width <= 0 {
            return;
        }
        Theme::draw_progress_bar(
            Rect {
                origin,
                size: self.measured,
            },
            self.current,
            self.total,
        );
    }
}

impl<M> View<M> for ProgressBar {
    crate::view::primitive!(M);
}
