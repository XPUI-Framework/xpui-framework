//! The button a popup offers to stop the work it stands for.

use alloc::borrow::Cow;

use super::{MARGIN_Y, below, inside};
use crate::SelectionStyle;
use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::Alignment2D;
use crate::view::{InputMask, Interactions, Node, Trigger};
use crate::widgets::Text;
use crate::widgets::controls::bar_height;

/// A [`Popup`](super::Popup)'s cancel button, its label and what it sends.
/// Public in name only, as the popup's other parts are.
pub struct Cancelling<'a, M> {
    label: Text<'a>,
    message: M,
    /// Whether it held the focus at the last interactions walk.
    pub(super) focused: bool,
}

impl<'a, M> Cancelling<'a, M> {
    pub(super) fn new(label: Cow<'a, str>, message: M) -> Self {
        Cancelling {
            label: Text::new(label),
            message,
            focused: false,
        }
    }

    /// The capsule: as tall as any button, its label centred with half that
    /// height clear at each end, its top centre at `at`.
    fn capsule(&self, at: Point) -> Rect {
        let height = bar_height();
        let width = Node::<()>::size(&self.label).width + height;
        Rect::new(at.x - width / 2, at.y, width, height)
    }
}

impl<M: Clone> super::sealed::Cancel<M> for Cancelling<'_, M> {
    fn measure(&mut self) {
        Node::<()>::measure(&mut self.label, Renderer::screen_size());
    }

    fn size(&self) -> Size {
        let capsule = self.capsule(Point::ORIGIN);
        Size::new(capsule.width(), capsule.height() + MARGIN_Y)
    }

    /// Paper, under the highlight while it holds the focus, with its label
    /// in ink: the popup's own mark, as a ring would not show on its panel.
    /// The paper first, as a host may lay a light grey as dots of ink over
    /// what is there.
    fn draw(&self, at: Point) {
        let capsule = self.capsule(at);
        crate::describe!("button", capsule, self.label.as_str(), "role" => "cancel",
            "focused" => crate::host::inspect::yes(self.focused));
        Renderer::fill_shape(capsule, Shape::Capsule, Ink::White);
        if self.focused {
            SelectionStyle::highlight().draw(capsule, Shape::Capsule, Insets::ZERO, true, false);
        }
        let line = Node::<()>::size(&self.label);
        let left = capsule.x() + (capsule.width() - line.width) / 2;
        let top = capsule.y() + (capsule.height() - line.height) / 2;
        Node::<()>::render(&self.label, Point::new(left, top));
    }

    /// Everything else on the screen goes out of reach while it is up, but
    /// the bar's back arrow, which is the Back key drawn; Back sends its
    /// message as it does, unless the screen claims it. A tap elsewhere
    /// outside it does nothing.
    fn declare(&mut self, text: &Text<'_>, alignment: Alignment2D, out: &mut Interactions<M>) {
        let size = super::sealed::Cancel::<M>::size(self);
        let (panel, at) = inside(text, alignment, size);
        let capsule = self.capsule(below(text, panel, at));
        out.capture_keeping_back(0, panel);
        out.dismiss_on_back(self.message.clone());
        let trigger = Trigger::Message(self.message.clone());
        self.focused = out.declare(capsule, InputMask::DEFAULT, trigger);
    }
}
