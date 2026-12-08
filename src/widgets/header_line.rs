//! The line above a value control, as a view.

use alloc::string::String;
use core::marker::PhantomData;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Theme, ThemeMetric};
use crate::layout::{Alignment, Alignment2D, HStack, Modifiers};
use crate::view::{Element, Interactions, Node, Reading, View};
use crate::widgets::Text;
use crate::widgets::readout::{self, Readout};

/// The line above a value control: its name at the leading edge, cut to
/// what its number leaves, and the number at the trailing one, a small gap
/// under both. As wide as it is offered, and nothing at all when it has
/// neither.
///
/// Above the track rather than beside it: a number at the trailing end takes
/// about a sixth of the track on a 296-wide panel, and separates the number
/// from the name. In the control rather than the screen because only the
/// control knows the working value while an edit is open.
pub(crate) struct HeaderLine<M> {
    title: Option<String>,
    number: Option<Number>,
    message: PhantomData<fn() -> M>,
}

impl<M> HeaderLine<M> {
    /// `title`, and `reading`'s value with `suffix` after it, either left out
    /// when `None`.
    pub(crate) fn new(
        title: Option<String>,
        suffix: Option<&'static str>,
        reading: Reading,
    ) -> Self {
        HeaderLine {
            title,
            number: suffix.map(|suffix| Number::new(reading, suffix)),
            message: PhantomData,
        }
    }
}

impl<M: 'static> View for HeaderLine<M> {
    type Message = M;

    /// The name filling what the number leaves, the number keeping its
    /// width, on one line as tall as the readout's font and the gap under it.
    fn body(self) -> impl Element<M> {
        let gap = Theme::metric(ThemeMetric::SpacingSmall);
        let height = readout::font().line_height() + gap;
        let empty = self.title.is_none() && self.number.is_none();
        (!empty).then(|| {
            let title = Text::new(self.title.unwrap_or_default()).font(readout::font());
            HStack::new(gap)
                .push(Modifiers::<M>::fill_width(title, Alignment::Start))
                .push_some(self.number)
                .compressible(Alignment::End)
                .frame_aligned(0, height, Alignment2D::TOP_LEADING)
        })
    }
}

/// The number: as wide as the widest the control shows, its value or its
/// maximum, so an edit that adds a digit never reaches the name, and drawn
/// against its trailing edge, so the last digit stays put as the value
/// changes. It follows an open edit while the keys are on the control it
/// heads, as the screen's value does not.
struct Number {
    value: i32,
    max: i32,
    suffix: &'static str,
    measured: Size,
}

impl Number {
    fn new(reading: Reading, suffix: &'static str) -> Self {
        Number {
            value: reading.value,
            max: reading.max,
            suffix,
            measured: Size::ZERO,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Number {}
impl<M> Node<M> for Number {
    fn measure(&mut self, _available: Size) {
        let font = readout::font();
        let width = |value: i32| font.text_width(Readout::new(value, self.suffix).as_str());
        self.measured = Size::new(width(self.value).max(width(self.max)), font.line_height());
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn interactions(&mut self, _origin: Point, out: &mut Interactions<M>) {
        // An open edit holds the value; the screen's has not moved and will
        // not until Confirm. Only the control the keys are on has one open.
        if out.parent_focused()
            && let Some(edited) = out.editing_value()
        {
            self.value = edited;
        }
    }

    fn render(&self, origin: Point) {
        let rect = Rect {
            origin,
            size: self.measured,
        };
        readout::draw(rect, self.value, self.suffix);
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Number {}
impl<M> Element<M> for Number {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;

    use crate::geometry::{Point, Size};
    use crate::host::Font;
    use crate::testing::{self, DrawOp, Node};
    use crate::view::{Interactions, Reading};
    use crate::{Slider, vstack};

    /// The numbers two headed sliders paint, an edit open on the second.
    fn numbers() -> Vec<String> {
        testing::install();
        testing::reset();
        let headed = |value: i32| {
            Slider::new(Reading { value, max: 100 })
                .on_change(|_| 0u8)
                .title("Level")
                .readout("%")
        };
        let mut view = testing::lower::<u8>(vstack![0; headed(25), headed(40)]);
        view.measure(testing::screen());
        let mut out = Interactions::new(1).editing(Some(77));
        view.interactions(Point::ORIGIN, &mut out);
        view.render(Point::ORIGIN);
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Text { text, .. } if text.ends_with('%') => Some(text),
                _ => None,
            })
            .collect()
    }

    /// An open edit is the number of the control it is open on, and of no
    /// other.
    #[test]
    fn only_the_control_the_keys_are_on_shows_the_edit() {
        assert_eq!(numbers(), ["25%", "77%"]);
    }

    /// Where a headed slider `width` wide draws its name and its number, by
    /// their left and right edges, with an edit open at `editing`.
    fn edges(value: i32, editing: Option<i32>, width: i32) -> ((i32, i32), (i32, i32)) {
        testing::install();
        testing::reset();
        let slider = Slider::new(Reading { value, max: 100 })
            .on_change(|_| 0u8)
            .title("A rather long title for a narrow slider row")
            .readout("%");
        let mut view = testing::lower::<u8>(slider);
        view.measure(Size::new(width, 400));
        let mut out = Interactions::new(0).editing(editing);
        view.interactions(Point::ORIGIN, &mut out);
        view.render(Point::ORIGIN);
        let font = Font::ui();
        let (mut title, mut number) = ((i32::MAX, i32::MIN), (0, 0));
        for op in testing::ops_log() {
            if let DrawOp::Text { origin, text, .. } = op {
                let right = origin.x + font.text_width(&text);
                match text.ends_with('%') {
                    true => number = (origin.x, right),
                    false => title = (title.0.min(origin.x), title.1.max(right)),
                }
            }
        }
        (title, number)
    }

    /// A long name is cut short of the number, which keeps the trailing
    /// edge, rather than drawn under it.
    #[test]
    fn a_long_title_is_cut_short_of_the_number() {
        let (title, number) = edges(100, None, 160);
        assert_eq!(number.1, 160, "the number keeps the trailing edge");
        assert!(
            title.1 < number.0,
            "the name reaches {title:?}, the number starts at {number:?}"
        );
    }

    /// An open edit that adds digits stays clear of the name: the room kept
    /// is the widest the control shows, not the value it was built with.
    #[test]
    fn an_edit_that_adds_digits_stays_clear_of_the_title() {
        let (title, number) = edges(5, Some(100), 160);
        assert_eq!(number.1, 160);
        assert!(
            title.1 < number.0,
            "the name reaches {title:?}, the number starts at {number:?}"
        );
    }
}
