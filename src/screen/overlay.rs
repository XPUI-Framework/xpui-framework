//! A drop-down panel over the current screen.

use alloc::string::String;

use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{Ink, Renderer, ScreenChrome, Shape, Theme, ThemeMetric};
use crate::layout::{
    Alignment, Alignment2D, Compressible, Frame, Modifiers, Padding, Report, VStack,
};
use crate::view::{Element, InputMask, Interactions, Node, Scrim, Stacking, Trigger, View};
use crate::widgets::Rectangle;

/// Thickness of the rule marking the panel's bottom edge.
const EDGE_THICKNESS: i32 = 2;

/// The root view for a panel that drops over whatever is already on screen.
///
/// Unlike [`NavigationScreen`](super::NavigationScreen) this deliberately
/// leaves the framebuffer below it intact, so the screen it opened over stays
/// visible and a tap down there can dismiss it. The owning activity must
/// therefore **not** clear before rendering.
///
/// The height is whatever the content needs, and the strip below it is the
/// dismiss target: a touch there landed on the screen showing through.
/// Content taller than the panel is offered runs off the band's bottom, and
/// nothing scrolls it back: a control down there still takes the key focus
/// with nothing of it showing, so keep a panel to what fits.
///
/// ```rust
/// # use xpui::{OverlayPanel, Reading, Scrim, Slider, vstack};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Brightness(i32), Warmth(i32), Dismiss }
/// # xpui::testing::install();
/// # let gap = 12;
/// # let brightness = Slider::new(Reading { value: 40, max: 100 }).on_change(Msg::Brightness);
/// # let warmth = Slider::new(Reading { value: 20, max: 100 }).on_change(Msg::Warmth);
/// # let _: OverlayPanel<Msg> =
/// OverlayPanel::new(vstack![gap; brightness, warmth])
///     .scrim(Scrim::Dim)            // push the screen below into the background
///     .on_scrim_tap(Msg::Dismiss)   // a touch down there closes the panel
/// # ;
/// ```
pub struct OverlayPanel<'a, M> {
    /// The content, inset into the band under the header.
    content: Padding<'a, M>,
    /// `None` defers to the activity's localized title.
    title: Option<String>,
    /// Sent when the preserved screen below the panel is tapped.
    scrim_tap: Option<M>,
    /// How that preserved screen is painted.
    scrim: Scrim,
}

impl<'a, M: Clone + 'static> OverlayPanel<'a, M> {
    /// A panel holding `content`, dropping down over the screen beneath.
    pub fn new(content: impl Element<M> + 'a) -> Self {
        let side = Theme::metric(ThemeMetric::ContentSidePadding);
        let header =
            Theme::metric(ThemeMetric::TopPadding) + Theme::metric(ThemeMetric::HeaderHeight);
        // Above and below the content, inside the band.
        let padding = Theme::metric(ThemeMetric::VerticalSpacing);
        let insets = Insets {
            top: header + padding,
            right: side,
            bottom: padding,
            left: side,
        };
        OverlayPanel {
            content: Padding::new(content, insets),
            title: None,
            scrim_tap: None,
            scrim: Scrim::None,
        }
    }

    /// Dismisses on a tap below the panel, where the screen it dropped over is
    /// still showing — the drop-down equivalent of a modal scrim.
    ///
    /// Declared as an ordinary interaction, so the runtime routes it like any
    /// other control and the screen never compares a touch against the panel's
    /// height.
    pub fn on_scrim_tap(mut self, message: M) -> Self {
        self.scrim_tap = Some(message);
        self
    }

    /// Dims the screen showing below the panel, so the panel reads as the
    /// foreground without its context being repainted or hidden.
    ///
    /// ```rust
    /// # use xpui::{OverlayPanel, Scrim, Text};
    /// # xpui::testing::install();
    /// # let content = Text::new("Frontlight");
    /// # let _: OverlayPanel<()> =
    /// OverlayPanel::new(content).scrim(Scrim::Dim)
    /// # ;
    /// ```
    pub fn scrim(mut self, scrim: Scrim) -> Self {
        self.scrim = scrim;
        self
    }

    /// Overrides the header title.
    ///
    /// Prefer the activity's own, already translated, title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl<'a, M: Clone + 'static> View for OverlayPanel<'a, M> {
    type Message = M;

    /// The band, cleared and edged, over the strip below it, where the screen
    /// it dropped over still shows: both the dimming and the dismiss target
    /// are that strip, so the region a tap closes is the region that looks
    /// tappable.
    fn body(self) -> impl Element<M> {
        let report =
            Report::new("dialog", self.title.as_deref().unwrap_or("")).state("role", "panel");
        // A solid rule along the bottom edge, so the panel reads as a
        // drop-down over the content rather than a partial repaint.
        let edge =
            Modifiers::<M>::frame(Rectangle::new(), 0, EDGE_THICKNESS).report(Report::none());
        // As wide as it is offered, and no taller, whatever the content:
        // what does not fit runs off the band's bottom. The frame keeps the
        // band to its own height in the stack, where only the strip grows.
        let band = Frame::new(
            Compressible::vertical(Element::lower(
                self.content.background_view(Header(self.title)),
            ))
            .fill_width(Alignment::Start),
        )
        // Clears only the band, so the screen underneath survives.
        .background(Shape::Rect, Ink::White)
        .overlay(edge)
        .align(Alignment2D::BOTTOM_LEADING)
        .report(report);
        let below = Below {
            dim: self.scrim == Scrim::Dim,
            tap: self.scrim_tap,
            measured: Size::ZERO,
        };
        VStack::new(0).push(band).push(below)
    }
}

/// The screen's header, drawn by the host across the top of the panel: the
/// title given, or the screen's own.
struct Header(Option<String>);

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Header {}
impl<M> Node<M> for Header {
    fn measure(&mut self, _available: Size) {}

    fn size(&self) -> Size {
        Size::ZERO
    }

    fn render(&self, _origin: Point) {
        match &self.0 {
            Some(title) => ScreenChrome::draw_header(title),
            None => ScreenChrome::draw_screen_header(),
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Header {}
impl<M> Element<M> for Header {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

/// The strip below the panel, as much as it is offered, dimmed or left as
/// the screen beneath painted it, and the dismiss target when there is one.
struct Below<M> {
    dim: bool,
    tap: Option<M>,
    measured: Size,
}

#[cfg(not(feature = "engine"))]
impl<M: Clone> crate::view::engine::ANode<M> for Below<M> {}
impl<M: Clone> Node<M> for Below<M> {
    fn measure(&mut self, available: Size) {
        self.measured = Size::new(available.width.max(0), available.height.max(0));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        if self.dim && !self.measured.is_empty() {
            Renderer::scrim(Rect {
                origin,
                size: self.measured,
            });
        }
    }

    /// Exactly the strip, never grown to a finger's reach: the region a tap
    /// closes is the region that looks tappable, and a strip with nothing
    /// showing has nothing to tap.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(message) = &self.tap
            && !self.measured.is_empty()
        {
            let strip = Rect {
                origin,
                size: self.measured,
            };
            out.declare(strip, InputMask::TAP, Trigger::Message(message.clone()));
        }
    }

    /// The strip takes whatever height the band leaves.
    fn stacking(&self) -> Stacking {
        Stacking::FLEXIBLE
    }
}

#[cfg(not(feature = "engine"))]
impl<M: Clone> crate::view::engine::AnElement<M> for Below<M> {}
impl<M: Clone> Element<M> for Below<M> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
