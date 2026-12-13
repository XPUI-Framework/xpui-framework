//! Views laid over one another.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::Alignment;
use crate::geometry::{Point, Size};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Stacking, View};

/// Where a view sits inside a larger box, on both axes.
///
/// ```rust
/// # use xpui::{Alignment, Alignment2D, Point, Size};
/// let corner = Alignment2D::BOTTOM_TRAILING;
/// assert_eq!(corner.vertical, Alignment::End);
/// assert_eq!(corner.offset(Size::new(100, 40), Size::new(20, 10)), Point::new(80, 30));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Alignment2D {
    /// Across: `Start` is the left.
    pub horizontal: Alignment,
    /// Down: `Start` is the top.
    pub vertical: Alignment,
}

impl Alignment2D {
    /// The top-left corner.
    pub const TOP_LEADING: Alignment2D = Alignment2D::new(Alignment::Start, Alignment::Start);
    /// Centred along the top edge.
    pub const TOP: Alignment2D = Alignment2D::new(Alignment::Center, Alignment::Start);
    /// The top-right corner.
    pub const TOP_TRAILING: Alignment2D = Alignment2D::new(Alignment::End, Alignment::Start);
    /// Centred down the left edge.
    pub const LEADING: Alignment2D = Alignment2D::new(Alignment::Start, Alignment::Center);
    /// The middle.
    pub const CENTER: Alignment2D = Alignment2D::new(Alignment::Center, Alignment::Center);
    /// Centred down the right edge.
    pub const TRAILING: Alignment2D = Alignment2D::new(Alignment::End, Alignment::Center);
    /// The bottom-left corner.
    pub const BOTTOM_LEADING: Alignment2D = Alignment2D::new(Alignment::Start, Alignment::End);
    /// Centred along the bottom edge.
    pub const BOTTOM: Alignment2D = Alignment2D::new(Alignment::Center, Alignment::End);
    /// The bottom-right corner.
    pub const BOTTOM_TRAILING: Alignment2D = Alignment2D::new(Alignment::End, Alignment::End);

    /// An alignment from one per axis.
    pub const fn new(horizontal: Alignment, vertical: Alignment) -> Self {
        Alignment2D {
            horizontal,
            vertical,
        }
    }

    /// Where `inner` sits inside `outer`, from `outer`'s top-left corner.
    ///
    /// Never negative: an `inner` larger than `outer` starts at its corner.
    pub fn offset(self, outer: Size, inner: Size) -> Point {
        let at = self.place(outer, inner);
        Point::new(at.x.max(0), at.y.max(0))
    }

    /// Where `inner` sits inside `outer`, from `outer`'s top-left corner,
    /// past `outer`'s edges when `inner` is the larger: half either side
    /// when centred. What a frame does with a child bigger than itself.
    #[inline(never)]
    pub(crate) fn place(self, outer: Size, inner: Size) -> Point {
        // `Start`, `Center` and `End` are 0, 1 and 2 halves of the slack: no
        // slack, half of it rounded down, all of it.
        let along = |alignment: Alignment, slack: i32| (slack * alignment as i32) >> 1;
        Point::new(
            along(self.horizontal, outer.width - inner.width),
            along(self.vertical, outer.height - inner.height),
        )
    }
}

impl Default for Alignment2D {
    fn default() -> Self {
        Alignment2D::CENTER
    }
}

/// Lays children over one another, the first at the back.
///
/// As large as its largest child, with each child placed in that box by the
/// stack's [`Alignment2D`], centred unless [`align`](ZStack::align) says
/// otherwise. Drawn back to front, and a tap goes to the frontmost child
/// that takes one.
///
/// ```rust
/// # use xpui::prelude::*;
/// # use xpui::{Alignment2D, Capsule};
/// # xpui::testing::install();
/// let button: ZStack<()> = zstack![
///     Modifiers::<()>::frame(Capsule::new(), NATURAL.width(120).height(40)),
///     Text::new("Play").bold().foreground(Ink::White),
/// ];
/// ```
pub struct ZStack<'a, M> {
    children: Vec<Box<dyn Node<M> + 'a>>,
    alignment: Alignment2D,
    measured: Size,
}

impl<M: 'static> Default for ZStack<'_, M> {
    fn default() -> Self {
        ZStack::new()
    }
}

impl<'a, M: 'static> ZStack<'a, M> {
    /// An empty stack that centres its children.
    pub fn new() -> Self {
        ZStack {
            children: Vec::new(),
            alignment: Alignment2D::CENTER,
            measured: Size::ZERO,
        }
    }

    /// Places every child by `alignment`.
    pub fn align(mut self, alignment: Alignment2D) -> Self {
        self.alignment = alignment;
        self
    }

    /// Lays `child` over those pushed before it.
    pub fn push(mut self, child: impl View<M> + 'a) -> Self {
        View::lower(child, Seal).push_into(&mut self.children);
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for ZStack<'_, M> {}
impl<M> Node<M> for ZStack<'_, M> {
    fn measure(&mut self, available: Size) {
        let mut size = Size::ZERO;
        for child in &mut self.children {
            child.measure(available);
            let own = child.size();
            size = Size::new(size.width.max(own.width), size.height.max(own.height));
        }
        self.measured = size;
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        for child in &self.children {
            let at = self.alignment.offset(self.measured, child.size());
            child.render(origin.offset(at.x, at.y));
        }
    }

    /// Declared back to front, so the front child's region is the later one,
    /// which is the one a tap resolves to.
    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let (alignment, measured) = (self.alignment, self.measured);
        for child in &mut self.children {
            let at = alignment.offset(measured, child.size());
            child.interactions(origin.offset(at.x, at.y), out);
        }
    }

    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: self.children.iter().any(|child| child.stacking().flexible),
            counts_across: true,
        }
    }
}

impl<M> View<M> for ZStack<'_, M> {
    crate::view::primitive!(M);
}

/// Views laid over one another, the first at the back, written as
/// [`vstack!`](crate::vstack) is.
///
/// ```rust
/// # use xpui::{Circle, Text, ZStack, zstack};
/// # xpui::testing::install();
/// # let _: ZStack<()> =
/// zstack![Circle::new().stroke(2), Text::new("7")]
/// # ;
/// ```
#[macro_export]
macro_rules! zstack {
    () => {
        $crate::ZStack::new()
    };
    ($($child:expr_2021),+ $(,)?) => {
        $crate::ZStack::new()$(.push($child))+
    };
}

#[cfg(test)]
mod tests;
