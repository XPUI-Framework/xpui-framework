//! A view that shows a window onto content taller than itself.

use alloc::boxed::Box;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Renderer, Theme};
use crate::view::{Element, InputMask, Interactions, Node};

/// Shows as much of its content as fits, and lets the rest be scrolled to.
///
/// Wrap a screen's content in one and everything below the fold becomes
/// reachable. The runtime scrolls to keep whatever holds focus on screen, so a
/// screen never tracks a scroll position itself; where focus cannot move, Up
/// and Down scroll by half the view instead.
///
/// ```rust
/// # use xpui::{List, ListRow, NavigationScreen, ScrollView, Section, Text, vstack};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Row(usize) }
/// # xpui::testing::install();
/// # let memory_rows = Text::new("182 KB free");
/// # let long_list =
/// #     List::new().extend((0..40).map(|row| ListRow::new("Setting").on_tap(Msg::Row(row))));
/// # let _: NavigationScreen<Msg> =
/// NavigationScreen::new(ScrollView::new(vstack![8;
///     Section::new("Memory", memory_rows),
///     Section::new("Scrolling", long_list),
/// ]))
/// # ;
/// ```
///
/// Content is drawn under a clip, so what overflows is discarded rather than
/// painted over the header and the button hints.
///
/// **One per screen.** The runtime owns a single scroll offset, so nesting two
/// would give both the same one.
pub struct ScrollView<'a, M> {
    content: Box<dyn Node<M> + 'a>,
    /// The band this view occupies, from `measure`.
    measured: Size,
    /// The content's natural height; bounds how far it can scroll.
    content_height: i32,
    /// Handed down by the runtime through `interactions`, and remembered for
    /// `render` — which is walked immediately afterwards, the same way `List`
    /// learns which row holds focus.
    offset: i32,
}

impl<'a, M: Clone + 'static> ScrollView<'a, M> {
    /// A scrolling window over `content`.
    pub fn new(content: impl Element<M> + 'a) -> Self {
        ScrollView {
            content: Box::new(Element::lower(content)),
            measured: Size::ZERO,
            content_height: 0,
            offset: 0,
        }
    }

    /// The furthest the content can scroll: the last item lands at the bottom
    /// rather than scrolling off into blank space.
    fn max_offset(&self) -> i32 {
        (self.content_height - self.measured.height).max(0)
    }

    /// The band the clip and the indicator use: the full panel width at this
    /// view's vertical extent.
    ///
    /// Wider than the content on purpose. The content keeps whatever side
    /// padding the screen gave it, and the indicator hangs at the panel's edge
    /// in that margin - where the eye expects it, and where a themed list puts
    /// its own.
    fn band(&self, origin: Point) -> Rect {
        Rect::new(
            0,
            origin.y,
            Renderer::screen_size().width,
            self.measured.height,
        )
    }
}

/// The height offered to content that may be as tall as it likes.
///
/// Large enough that nothing real reaches it, small enough that a stack can
/// add several of them without leaving `i32`.
pub const UNBOUNDED: i32 = 1 << 24;

#[cfg(not(feature = "engine"))]
impl<M: Clone + 'static> crate::view::engine::ANode<M> for ScrollView<'_, M> {}
impl<M: Clone + 'static> Node<M> for ScrollView<'_, M> {
    fn measure(&mut self, available: Size) {
        // Measured against its natural height, not the band, or rows are
        // squeezed to fit. `UNBOUNDED` rather than `i32::MAX`: several views
        // echo the height they were offered — `Spacer`, `Modal`, a nested
        // `ScrollView` — and a stack adds that to its siblings, which with
        // `i32::MAX` overflows into a negative height or a scroll offset of
        // two billion.
        self.content.measure(Size::new(available.width, UNBOUNDED));
        self.content_height = self.content.size().height;
        self.measured = available;
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.offset = out.scroll().clamp(0, self.max_offset());

        let viewport = self.band(origin);
        out.set_viewport(viewport, self.content_height);

        // Declared at their scrolled positions, so a touch lands on what the
        // eye sees.
        let shifted = Point::new(origin.x, origin.y - self.offset);
        let before = out.len();
        self.content.interactions(shifted, out);

        // Anything scrolled out of sight keeps its focus stop — that is how it
        // can be reached at all — but must not take a touch: its rect now lies
        // over the chrome, where a tap means something else entirely.
        out.restrict_outside(before, viewport, InputMask::TAP.union(InputMask::DRAG));
    }

    fn render(&self, origin: Point) {
        let viewport = self.band(origin);

        Renderer::clip(viewport);
        self.content
            .render(Point::new(origin.x, origin.y - self.offset));
        Renderer::clear_clip();

        // After the clip is lifted: the indicator sits at the viewport's edge
        // and would otherwise be trimmed by it. The host draws nothing when
        // the content already fits.
        Theme::draw_scroll_indicator(
            viewport,
            self.content_height,
            self.measured.height,
            self.offset,
        );
    }
}

#[cfg(not(feature = "engine"))]
impl<M: Clone + 'static> crate::view::engine::AnElement<M> for ScrollView<'_, M> {}
impl<M: Clone + 'static> Element<M> for ScrollView<'_, M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
