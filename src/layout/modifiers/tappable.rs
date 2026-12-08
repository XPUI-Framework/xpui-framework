//! Makes any view report a touch as a message.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::screen::Holds;
use crate::view::{Element, InputMask, Interactions, Node, Stacking, Trigger};

/// Makes any view report a touch as a message.
///
/// Built by [`on_tap`](crate::Modifiers::on_tap),
/// [`on_touch`](crate::Modifiers::on_touch) and
/// [`on_long_press`](crate::Modifiers::on_long_press).
///
/// The visible size is unchanged; only the *hit* area grows, to at least the
/// theme's minimum touch target. A 6px "−" glyph is a legitimate control but an
/// impossible thing to hit with a finger, so the target is widened around it.
///
/// ```rust
/// # use xpui::{Icon, IconRef, Modifiers, Text};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Decrement, ShowContextMenu, Toggle }
/// # xpui::testing::install();
/// # let row = Text::new("Wi-Fi");
/// # let icon = Icon::new(IconRef::new(0));
/// Text::new("-").on_tap(Msg::Decrement);
/// row.on_long_press(Msg::ShowContextMenu);
/// icon.on_touch(Msg::Toggle);   // touch only, stays out of the focus order
/// ```
pub struct Tappable<V, M> {
    child: V,
    message: M,
    mask: InputMask,
    /// The long-press timing, when `mask` asks for one: set where the mask is
    /// chosen, so a tappable that never accepts a long press links none of it.
    holds: Option<Holds<M>>,
}

impl<V, M> Tappable<V, M> {
    /// `child`, sending `message` when tapped or activated.
    pub(crate) fn new(child: V, message: M) -> Self {
        Tappable::masked(child, message, InputMask::DEFAULT)
    }

    /// `child`, sending `message` for `mask`, which has no long press.
    pub(crate) fn masked(child: V, message: M, mask: InputMask) -> Self {
        Tappable {
            child,
            message,
            mask,
            holds: None,
        }
    }

    /// Replaces the accepted input kinds, which are [`InputMask::DEFAULT`] (a
    /// tap plus button focus) until this is called.
    ///
    /// A mask with [`InputMask::LONG_PRESS`] also has the runtime time a held
    /// finger on this tree, as [`Interactions::declare`] does for one.
    #[inline(always)]
    pub fn accepting(mut self, mask: InputMask) -> Self {
        self.mask = mask;
        self.holds = mask.contains(InputMask::LONG_PRESS).then(Holds::new);
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M: Clone> crate::view::engine::ANode<M> for Tappable<V, M> {}
impl<V: Node<M>, M: Clone> Node<M> for Tappable<V, M> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        if let Some(holds) = self.holds {
            out.watch_holds(holds);
        }
        // Before the child, so wrapping a container still resolves to the
        // innermost control: the later declaration wins where both reach.
        let drawn = self.child.bounds(origin);
        let mask = self.mask.union(InputMask::GROWN);
        out.declare_watched(drawn, mask, Trigger::Message(self.message.clone()));
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M: Clone> crate::view::engine::AnElement<M> for Tappable<V, M> {}
impl<V: Node<M>, M: Clone> Element<M> for Tappable<V, M> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

/// `bounds` grown to the theme's minimum touch target, centred on what was
/// drawn.
pub(crate) fn touch_area(bounds: Rect) -> Rect {
    let minimum = Theme::metric(ThemeMetric::MinTouchSize);
    let grow_x = (minimum - bounds.width()).max(0) / 2;
    let grow_y = (minimum - bounds.height()).max(0) / 2;
    Rect::new(
        bounds.x() - grow_x,
        bounds.y() - grow_y,
        bounds.width() + grow_x * 2,
        bounds.height() + grow_y * 2,
    )
}
