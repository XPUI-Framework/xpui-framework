//! How far a finger reaches a control: what it drew, or the theme's minimum
//! touch target around it when it asked for one.

use super::{InputMask, Interaction};
use crate::geometry::{Point, Rect};
use crate::layout::touch_area;

impl<M> Interaction<M> {
    /// Where a touch reaches this control.
    ///
    /// [`rect`](Interaction::rect), or for a control that asked for a
    /// finger's reach, as [`Tappable`](crate::modified::Tappable) does, the theme's
    /// minimum touch target centred on it.
    pub fn reach(&self) -> Rect {
        match self.mask.contains(InputMask::GROWN) {
            true => touch_area(self.rect),
            false => self.rect,
        }
    }

    /// Whether a touch at `point`, outside [`rect`](Interaction::rect),
    /// reaches this control all the same: [`reach`](Interaction::reach) for
    /// a theme whose minimum touch target is `finger`, without building it.
    pub(crate) fn reaches(&self, point: Point, finger: i32) -> bool {
        let across = (finger - self.rect.width()).max(0) / 2;
        let down = (finger - self.rect.height()).max(0) / 2;
        self.mask.contains(InputMask::GROWN)
            && point.x >= self.rect.x() - across
            && point.x < self.rect.right() + across
            && point.y >= self.rect.y() - down
            && point.y < self.rect.bottom() + down
    }
}

/// Two masks are equal when they accept the same inputs: whether a control
/// asked for a finger's reach is not an input.
impl PartialEq for InputMask {
    fn eq(&self, other: &InputMask) -> bool {
        self.without(InputMask::GROWN).0 == other.without(InputMask::GROWN).0
    }
}

impl Eq for InputMask {}
