//! A progress bar and its figure.

use alloc::string::String;
use core::marker::PhantomData;

use crate::host::Font;
use crate::layout::{Alignment, Alignment2D, HStack, Modifiers, Report};
use crate::view::{Element, View};
use crate::widgets::{ProgressBar, Text};

/// Between the bar and its label.
const GAP: i32 = 8;

/// A progress bar with its figure after it: "62%" unless told otherwise.
///
/// The figure's room is as wide as "100%" whatever the value, so a column of
/// these lines its bars up, and a bar does not jump as its number grows. A
/// [`label`](ProgressView::label) gets the room its own text needs instead.
/// It takes the width it is offered.
///
/// ```rust
/// # use xpui::ProgressView;
/// # xpui::testing::install();
/// ProgressView::<()>::percent(62);
/// ProgressView::<()>::new(3, 12).label("3 of 12");
/// ```
pub struct ProgressView<M> {
    current: u32,
    total: u32,
    label: Option<String>,
    message: PhantomData<fn() -> M>,
}

impl<M> ProgressView<M> {
    /// `current` out of `total`, labelled with the percentage.
    pub fn new(current: u32, total: u32) -> Self {
        ProgressView {
            current,
            total,
            label: None,
            message: PhantomData,
        }
    }

    /// `percent` out of 100.
    pub fn percent(percent: u32) -> Self {
        Self::new(percent.min(100), 100)
    }

    /// Labels it `label` rather than with the percentage.
    ///
    /// An empty label leaves the bar alone: across the whole width, and only
    /// as tall as the bar, with no line kept for a figure.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(super) fn percentage(&self) -> i32 {
        if self.total == 0 {
            return 0;
        }
        // 32-bit: a `u64` divide costs a kilobyte on a 32-bit target. Scaled
        // down first, so `current * 100` cannot overflow.
        let shift = (32 - self.total.leading_zeros()).saturating_sub(24);
        let total = (self.total >> shift).max(1);
        let current = (self.current.min(self.total) >> shift).min(total);
        (current * 100 / total) as i32
    }
}

/// Every figure a bar can show, "0%" to "100%", one after another: sliced
/// rather than formatted, so a bar links no number formatting.
const FIGURES: &str = concat!(
    "0%1%2%3%4%5%6%7%8%9%",
    "10%11%12%13%14%15%16%17%18%19%20%21%22%23%24%25%26%27%28%29%",
    "30%31%32%33%34%35%36%37%38%39%40%41%42%43%44%45%46%47%48%49%",
    "50%51%52%53%54%55%56%57%58%59%60%61%62%63%64%65%66%67%68%69%",
    "70%71%72%73%74%75%76%77%78%79%80%81%82%83%84%85%86%87%88%89%",
    "90%91%92%93%94%95%96%97%98%99%100%",
);

/// `percent`, in `0..=100`, as a figure from [`FIGURES`].
pub(super) fn percent_figure(percent: i32) -> &'static str {
    let percent = percent.clamp(0, 100) as usize;
    let (start, len) = match percent {
        0..10 => (2 * percent, 2),
        10..100 => (20 + 3 * (percent - 10), 3),
        _ => (290, 4),
    };
    FIGURES.get(start..start + len).unwrap_or("")
}

/// What a bar reports: its label, value and total.
fn report(label: &str, current: u32, total: u32) -> Report {
    #[cfg(feature = "inspect")]
    {
        let number = |value: u32| crate::host::inspect::Num::new(value as i32);
        let (value, total) = (number(current), number(total));
        Report::new("progress", label)
            .state("value", value.as_str())
            .state("total", total.as_str())
            .whole()
    }
    #[cfg(not(feature = "inspect"))]
    {
        let _ = (current, total);
        Report::new("progress", label)
    }
}

impl<M: 'static> View for ProgressView<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        let report = report(
            self.label.as_deref().unwrap_or(""),
            self.current,
            self.total,
        );
        let font = Font::ui_small();
        // The room is the widest the figure can be, laid out and not drawn,
        // so it shrinks as a cut text does when half the width is less.
        let (figure, widest) = match self.label {
            Some(label) if label.is_empty() => (None, String::new()),
            Some(label) => (Some(label.clone()), label),
            None => (
                Some(percent_figure(self.percentage()).into()),
                "100%".into(),
            ),
        };
        let figure = figure.map(|figure| {
            Modifiers::<M>::hidden_if(Text::new(widest).font(font), true)
                .overlay(Text::new(figure).font(font))
                .align(Alignment2D::TRAILING)
                .max_width_share(1, 2)
        });
        HStack::new(GAP)
            .align(Alignment::Center)
            .push(ProgressBar::new(self.current, self.total).flexible())
            .push_some(figure)
            // Too narrow for the gap and the room: the gap goes, not the
            // offer, and the figure keeps the trailing edge.
            .compressible(Alignment::End)
            .report(report)
    }
}
