//! Short labels in outlined capsules, wrapping onto as many lines as they
//! need: shown, or each a control of its own.

use crate::geometry::{Point, Rect, Size};
use crate::host::text_layout;
use crate::host::{Font, Ink, Renderer, Shape};
use crate::layout::{AROUND, CONTROL_SPACING, mark_behind, mark_over};
use crate::view::{InputMask, Interactions, Node, Trigger, View};

/// Room above and below a tag's text.
const PAD: i32 = 3;
/// Room before and after a tag's text, inside the capsule's round ends.
const SIDE: i32 = 8;
/// The gap between two tags on a line, and between two lines: a focus ring
/// round one stays 2 px clear of the next.
const GAP: i32 = CONTROL_SPACING;

/// Short labels in outlined capsules, as many to a line as fit and the rest
/// on the lines below: a book's categories, a recipe's diets.
///
/// Shown only, unless [`on_tag_tap`](TagList::on_tag_tap) makes the tags
/// controls; then a tag it has no message for is its words alone, without
/// the outline. A capsule is never split across lines; one wider than the line
/// ends in an ellipsis. Nothing at all when there are no tags.
///
/// ```rust
/// # use xpui::TagList;
/// # #[derive(Clone)]
/// # enum Msg { Subject(usize) }
/// # xpui::testing::install();
/// let tags = ["Science Fiction", "Classics"];
/// let linked = [true, false];
/// TagList::new(tags).on_tag_tap(|index| linked[index].then_some(Msg::Subject(index)));
/// ```
pub struct TagList<I, A = ()> {
    tags: I,
    action: A,
    measured: Size,
    /// The tag that holds focus, by its place in `tags`.
    focused: Option<usize>,
    /// The tags shown on, a bit each by place: filter chips.
    selected: u64,
}

impl<I> TagList<I>
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
{
    /// Shows each of `tags`, in order, read again on every pass rather than
    /// copied: a slice, an array, or the parts of a string split apart.
    pub fn new(tags: I) -> Self {
        TagList {
            tags,
            action: (),
            measured: Size::ZERO,
            focused: None,
            selected: 0,
        }
    }

    /// Makes each tag that `action` has a message for, by its place in the
    /// list, a control: focus walks them line by line, and a tap or Confirm
    /// sends it. A tag it has none for stays a label, which focus passes by.
    /// A screen opens on its first other control when it has one, not on a
    /// tag. A finger reaches a tag from the theme's minimum touch target
    /// round it, as it does any control that asks.
    pub fn on_tag_tap<M, F>(self, action: F) -> TagList<I, F>
    where
        F: Fn(usize) -> Option<M>,
    {
        TagList {
            tags: self.tags,
            action,
            measured: self.measured,
            focused: None,
            selected: 0,
        }
    }
}

/// The face tags are set in.
fn font() -> Font {
    Font::ui_small()
}

/// Where each tag goes on lines `width` wide, handed to `put` with its
/// plaque; the size of the whole. Only the walk is generic: the placing is
/// one copy whatever holds the tags.
fn place<I>(tags: &I, width: i32, put: &mut dyn FnMut(Rect, &str)) -> Size
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
{
    let mut lines = Lines {
        width,
        height: font().line_height() + 2 * PAD,
        at: Point::ORIGIN,
        size: Size::ZERO,
    };
    for tag in tags.clone() {
        lines.put(tag.as_ref(), put);
    }
    lines.size
}

/// The lines tags are placed on, as far as they have got.
struct Lines {
    width: i32,
    height: i32,
    /// Where the next tag goes, if it fits on this line.
    at: Point,
    size: Size,
}

impl Lines {
    #[inline(never)]
    fn put(&mut self, tag: &str, put: &mut dyn FnMut(Rect, &str)) {
        let plaque = (font().text_width(tag) + 2 * SIDE).min(self.width);
        if self.at.x > 0 && self.at.x + plaque > self.width {
            self.at = Point::new(0, self.at.y + self.height + GAP);
        }
        put(Rect::new(self.at.x, self.at.y, plaque, self.height), tag);
        self.size = Size::new(
            self.size.width.max(self.at.x + plaque),
            self.at.y + self.height,
        );
        self.at.x += plaque + GAP;
    }
}

/// `plaque`, placed from the list's `origin`.
fn moved(plaque: Rect, origin: Point) -> Rect {
    Rect {
        origin: origin.offset(plaque.x(), plaque.y()),
        size: plaque.size,
    }
}

/// One tag: solid with light words when `on`, else its words, outlined
/// when `outlined`; the words cut short if the plaque is. `focused` says
/// whether it holds focus, for a tag that can.
fn paint(plaque: Rect, tag: &str, focused: Option<bool>, outlined: bool, on: bool) {
    let font = font();
    let ink = if on {
        Renderer::fill_shape(plaque, Shape::Capsule, Ink::Black);
        Ink::White
    } else {
        if outlined {
            Renderer::stroke_shape(plaque, Shape::Capsule, 1, Ink::Black);
        }
        Ink::Black
    };
    let room = plaque.width() - 2 * SIDE;
    text_layout::cut(plaque.origin.offset(SIDE, PAD), tag, font, room, ink, false);
    #[cfg(feature = "inspect")]
    {
        let cut = if font.text_width(tag) > room {
            "yes"
        } else {
            "no"
        };
        match focused {
            None => crate::describe!("tag", plaque, tag, "cut" => cut),
            Some(focused) => crate::describe!("tag", plaque, tag, "cut" => cut,
                "focused" => if focused { "yes" } else { "no" }),
        }
    }
    #[cfg(not(feature = "inspect"))]
    let _ = focused;
}

#[cfg(not(feature = "engine"))]
impl<M, I, A> crate::view::engine::ANode<M> for TagList<I, A> {}

impl<I, F> TagList<I, F> {
    /// Shows the tags whose bits are set in `set` (the first tag's is
    /// `1`) as on, solid with light words, and the rest as they were: a
    /// row of filter chips. Tags past the 64th are never on.
    pub fn selected(mut self, set: u64) -> Self {
        self.selected = set;
        self
    }
}

/// Shown only: no input declared, none paid for.
impl<M, I> Node<M> for TagList<I>
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
{
    fn measure(&mut self, available: Size) {
        self.measured = place(&self.tags, available.width, &mut |_, _| {});
    }

    fn size(&self) -> Size {
        self.measured
    }

    /// The lines are as wide as the widest of them, which wraps the tags
    /// where the width offered did: every tag that fitted ends inside it.
    fn render(&self, origin: Point) {
        place(&self.tags, self.measured.width, &mut |plaque, tag| {
            paint(moved(plaque, origin), tag, None, true, false);
        });
    }
}

/// Tags that act: those with a message are focused and tapped, one by one.
impl<M, I, F> Node<M> for TagList<I, F>
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
    F: Fn(usize) -> Option<M>,
{
    fn measure(&mut self, available: Size) {
        self.measured = place(&self.tags, available.width, &mut |_, _| {});
    }

    fn size(&self) -> Size {
        self.measured
    }

    /// Marked while it holds focus, in the selection style in force.
    fn render(&self, origin: Point) {
        let mut index = 0;
        place(&self.tags, self.measured.width, &mut |plaque, tag| {
            let plaque = moved(plaque, origin);
            let focused = self.focused == Some(index);
            // A tag with nothing to open is its words alone: the outline
            // says a tag acts.
            let acts = (self.action)(index).is_some();
            let on = index < 64 && self.selected & (1 << index) != 0;
            if focused {
                mark_behind(plaque, Shape::Capsule, AROUND, on);
            }
            paint(plaque, tag, Some(focused), acts, on);
            if focused {
                mark_over(plaque, Shape::Capsule, AROUND);
            }
            index += 1;
        });
    }

    /// Secondary: a screen opens on another control when it has one.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let (action, mut focused, mut index) = (&self.action, None, 0);
        let mask = InputMask::DEFAULT.union(InputMask::GROWN);
        place(&self.tags, self.measured.width, &mut |plaque, _| {
            if let Some(message) = action(index) {
                let drawn = moved(plaque, origin);
                if out.declare_secondary(drawn, mask, Trigger::Message(message)) {
                    focused = Some(index);
                }
            }
            index += 1;
        });
        self.focused = focused;
    }
}

impl<M, I> View<M> for TagList<I>
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
{
    crate::view::primitive!(M);
}

impl<M, I, F> View<M> for TagList<I, F>
where
    I: IntoIterator + Clone,
    I::Item: AsRef<str>,
    F: Fn(usize) -> Option<M>,
{
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests;
