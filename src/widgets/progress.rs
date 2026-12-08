//! A themed progress bar.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::view::{Element, Node};

/// Shows `current` out of `total`, drawn by the theme so it matches the
/// host's own.
///
/// Spans the width it is given; its height comes from the theme unless
/// overridden with [`height`](ProgressBar::height).
///
/// ```rust
/// # use xpui::ProgressBar;
/// # xpui::testing::install();
/// # let (page, total) = (12, 340);
/// ProgressBar::new(page, total);
/// ProgressBar::percent(72);
/// ```
pub struct ProgressBar {
    current: u32,
    total: u32,
    height: Option<i32>,
    measured: Size,
}

impl ProgressBar {
    /// A bar at `current` out of `total`.
    ///
    /// A zero `total` draws nothing rather than dividing by zero, and nor
    /// does a bar left no width.
    pub fn new(current: u32, total: u32) -> Self {
        ProgressBar {
            current,
            total,
            height: None,
            measured: Size::ZERO,
        }
    }

    /// A bar at `percent` of the way along, clamped to 0-100.
    pub fn percent(percent: u32) -> Self {
        ProgressBar::new(percent.min(100), 100)
    }

    /// Overrides the theme's bar height.
    pub fn height(mut self, height: i32) -> Self {
        self.height = Some(height);
        self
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

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for ProgressBar {}
impl<M> Element<M> for ProgressBar {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
