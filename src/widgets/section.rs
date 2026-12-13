//! A titled group of content.

use alloc::borrow::Cow;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::layout::{Description, Modifiers, VStack};
use crate::view::{AnyView, Node, View};

/// A heading with content beneath it, for splitting a screen into groups.
///
/// The heading is drawn by the theme's own sub-header, so it matches the
/// host's headings rather than being a bold `Text` that looks similar.
///
/// ```rust
/// # use xpui::{List, ListRow, Section};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Light }
/// # xpui::testing::install();
/// # let heading = "Display";
/// # let list = List::new().push(ListRow::new("Frontlight").on_tap(Msg::Light));
/// Section::new(heading, list);
/// ```
pub struct Section<'a, M> {
    title: Cow<'a, str>,
    content: AnyView<'a, M>,
}

impl<'a, M: 'static> Section<'a, M> {
    /// `content` under a heading reading `title`.
    pub fn new(title: impl Into<Cow<'a, str>>, content: impl View<M> + 'a) -> Self {
        Section {
            title: title.into(),
            content: content.boxed(),
        }
    }
}

impl<'a, M: 'static> View<M> for Section<'a, M> {
    fn body(self) -> impl View<M> {
        let report = Description::new("group", &self.title).state("role", "section");
        VStack::new(Theme::metric(ThemeMetric::SpacingSmall))
            .push(SubHeader {
                title: self.title,
                measured: Size::ZERO,
            })
            .push(self.content.flexible())
            .describe(report)
    }
}

/// The host's sub-header: drawn by the theme, as wide as it is offered and
/// as tall as the theme's heading line (see `ThemeMetric::SubHeaderHeight`).
struct SubHeader<'a> {
    title: Cow<'a, str>,
    measured: Size,
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for SubHeader<'_> {}
impl<M> Node<M> for SubHeader<'_> {
    fn measure(&mut self, available: Size) {
        let height = Theme::metric(ThemeMetric::SubHeaderHeight);
        self.measured = Size::exact(available.width, height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let rect = Rect {
            origin,
            size: self.measured,
        };
        Theme::draw_sub_header(rect, &self.title, None);
    }
}

impl<M> View<M> for SubHeader<'_> {
    crate::view::primitive!(M);
}
