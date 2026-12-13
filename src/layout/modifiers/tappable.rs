//! Makes any view report a touch as a message.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::screen::Holds;
use crate::view::engine::Seal;
use crate::view::{InputMask, Interactions, Node, Stacking, Trigger, View};

/// Makes any view report a touch as a message.
///
/// Built by [`on_tap`](crate::Modifiers::on_tap) and
/// [`on_long_press`](crate::Modifiers::on_long_press).
///
/// The visible size is unchanged; only the *hit* area grows, to at least the
/// theme's minimum touch target. A 6px "−" glyph is a legitimate control but an
/// impossible thing to hit with a finger, so the target is widened around it.
///
/// ```rust
/// # use xpui::{Modifiers, Text};
/// # #[derive(Clone, Copy)]
/// # enum Msg { Decrement, ShowContextMenu }
/// # xpui::testing::install();
/// # let row = Text::new("Wi-Fi");
/// Text::new("-").on_tap(Msg::Decrement);
/// row.on_long_press(Msg::ShowContextMenu);
/// ```
pub struct Tappable<V, M> {
    child: V,
    tap: Tap<M>,
}

/// Everything a [`Tappable`] holds but its child: generic over the message
/// alone, so its declaring is linked once, not once per child type.
struct Tap<M> {
    message: M,
    mask: InputMask,
    /// The long-press timing, when `mask` asks for one: set where the mask is
    /// chosen, so a tappable that never accepts a long press links none of it.
    holds: Option<Holds<M>>,
}

impl<M: Clone> Tap<M> {
    /// Declares the view drawn at `drawn` into `out`, its touch area grown.
    #[inline(never)]
    fn declare(&self, drawn: Rect, out: &mut Interactions<M>) {
        if let Some(holds) = self.holds {
            out.watch_holds(holds);
        }
        let mask = self.mask.union(InputMask::GROWN);
        out.declare_watched(drawn, mask, Trigger::Message(self.message.clone()));
    }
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
            tap: Tap {
                message,
                mask,
                holds: None,
            },
        }
    }

    /// Replaces the accepted input kinds, which are [`InputMask::DEFAULT`] (a
    /// tap plus button focus) until this is called.
    ///
    /// A mask with [`InputMask::LONG_PRESS`] also has the runtime time a held
    /// finger on this tree, as [`Interactions::declare`] does for one.
    #[inline(always)]
    pub fn accepting(mut self, mask: InputMask) -> Self {
        self.tap.mask = mask;
        self.tap.holds = mask.contains(InputMask::LONG_PRESS).then(Holds::new);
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
        // Before the child, so wrapping a container still resolves to the
        // innermost control: the later declaration wins where both reach.
        self.tap.declare(self.child.bounds(origin), out);
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M: Clone> View<M> for Tappable<V, M> {
    crate::view::primitive!(M);
}

/// `view`, sending `message` for a tap and joining no focus order on any
/// board: for a part of a control the keys already reach another way, as a
/// stepper's glyphs are reached by Left and Right.
pub(crate) fn tap_only<V: View<M>, M>(view: V, message: M) -> Tappable<impl Node<M>, M> {
    Tappable::masked(View::lower(view, Seal), message, InputMask::TAP)
}

/// `bounds` grown to the theme's minimum touch target, centred on what was
/// drawn.
pub(crate) fn touch_area(bounds: Rect) -> Rect {
    let minimum = Theme::metric(ThemeMetric::MinTouchSize);
    let grow_x = (minimum - bounds.width()).max(0) / 2;
    let grow_y = (minimum - bounds.height()).max(0) / 2;
    Rect::exact(
        bounds.x() - grow_x,
        bounds.y() - grow_y,
        bounds.width() + grow_x * 2,
        bounds.height() + grow_y * 2,
    )
}
