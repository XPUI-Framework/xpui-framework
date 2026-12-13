//! The first of two views that fits the width it is offered.

use crate::geometry::{Point, Size};
use crate::layout::INFINITY;
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Stacking, View};

/// Shows `first` when its natural width fits the width offered, and `second`
/// otherwise: a figure in a large font, or in a smaller one when the large
/// one would be cut.
///
/// `first` is measured once with the width unbounded, to find its natural
/// width, then again with what is offered. Only the one shown is rendered and
/// interacts. Nest another `ViewThatFits` as `second` for more alternatives.
///
/// ```rust
/// # use xpui::testing::{self, Node};
/// # use xpui::{Font, Point, Size, Text, ViewThatFits};
/// testing::install();
/// # assert_ne!(Font::title().id(), Font::ui().id(), "two faces to tell apart");
/// let drawn_in = |width| {
///     testing::reset();
///     let figure = ViewThatFits::new(
///         Text::new("1,204").font(Font::title().bold()),
///         Text::new("1,204").font(Font::ui().bold()),
///     );
///     let mut figure = testing::lower::<()>(figure);
///     figure.measure(Size::new(width, 100));
///     figure.render(Point::ORIGIN);
///     testing::drawn_text()[0].3
/// };
/// assert_eq!(drawn_in(480), Font::title().id().0, "room for the large one");
/// assert_eq!(drawn_in(30), Font::ui().id().0, "too narrow: the smaller one");
/// ```
pub struct ViewThatFits<A, B> {
    first: A,
    second: B,
}

impl<A, B> ViewThatFits<A, B> {
    /// `first` when it fits, else `second`.
    pub fn new(first: A, second: B) -> Self {
        ViewThatFits { first, second }
    }
}

/// What a [`ViewThatFits`] is drawn as: both alternatives lowered, and the
/// choice the last measure made.
struct Fits<A, B> {
    first: A,
    second: B,
    /// Whether the last measure chose `first`.
    fits: bool,
}

#[cfg(not(feature = "engine"))]
impl<A: Node<M>, B: Node<M>, M> crate::view::engine::ANode<M> for Fits<A, B> {}
impl<A: Node<M>, B: Node<M>, M> Node<M> for Fits<A, B> {
    fn measure(&mut self, available: Size) {
        self.first.measure(Size::new(INFINITY, available.height));
        self.fits = self.first.size().width <= available.width;
        match self.fits {
            true => self.first.measure(available),
            false => self.second.measure(available),
        }
    }

    fn size(&self) -> Size {
        match self.fits {
            true => self.first.size(),
            false => self.second.size(),
        }
    }

    fn render(&self, origin: Point) {
        match self.fits {
            true => self.first.render(origin),
            false => self.second.render(origin),
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        match self.fits {
            true => self.first.interactions(origin, out),
            false => self.second.interactions(origin, out),
        }
    }

    fn stacking(&self) -> Stacking {
        match self.fits {
            true => self.first.stacking(),
            false => self.second.stacking(),
        }
    }
}

impl<A: View<M>, B: View<M>, M> View<M> for ViewThatFits<A, B> {
    #[inline(always)]
    fn body(self) -> impl View<M> {
        self
    }

    #[inline(always)]
    fn lower(self, _: Seal) -> impl Node<M> {
        Fits {
            first: self.first.lower(Seal),
            second: self.second.lower(Seal),
            fits: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Font;
    use crate::testing;
    use crate::view::View;
    use crate::widgets::{Button, Text};

    fn chosen(width: i32) -> Size {
        testing::install();
        let large = Text::new("1,204").font(Font::title().bold());
        let small = Text::new("1,204").font(Font::ui().bold());
        let mut fits = View::<()>::lower(ViewThatFits::new(large, small), Seal);
        fits.measure(Size::new(width, 100));
        fits.size()
    }

    /// Either alternative is any view, a component of the app's own or a
    /// control, and only the one shown declares its taps.
    #[test]
    fn either_alternative_is_any_view() {
        struct Figure;
        impl View<u8> for Figure {
            fn body(self) -> impl View<u8> {
                Text::new("1,204")
            }
        }
        testing::install();
        let button = Button::new("Open", 1u8);
        let mut fits = View::<u8>::lower(ViewThatFits::new(Figure, button), Seal);
        let mut out = Interactions::new(0);
        fits.measure(Size::new(1, 100));
        fits.interactions(Point::ORIGIN, &mut out);
        assert_eq!(
            out.items().len(),
            1,
            "the button, shown in the figure's place"
        );
        let mut out = Interactions::new(0);
        fits.measure(Size::new(400, 100));
        fits.interactions(Point::ORIGIN, &mut out);
        assert!(out.items().is_empty(), "the figure, which takes no taps");
    }

    /// The first when its natural width fits, even exactly; the second when it
    /// would be cut, never the first cut to the width.
    #[test]
    fn the_first_view_is_shown_only_when_its_whole_width_fits() {
        testing::install();
        let large = Font::title().bold();
        let small = Font::ui().bold();
        let whole = large.text_width("1,204");
        let line = |font: Font| font.line_height();
        assert_eq!(chosen(whole), Size::new(whole, line(large)));
        let narrower = chosen(whole - 1);
        assert_eq!(narrower.height, line(small));
        assert_eq!(narrower.width, small.text_width("1,204").min(whole - 1));
    }
}
