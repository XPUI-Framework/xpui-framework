//! A row of destinations along the bottom of a screen.

use alloc::vec::Vec;

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Renderer, Shape};
use crate::layout::draw_ring;
use crate::view::{InputMask, Interactions, Trigger, View};
use crate::widgets::controls::bar_height;
use crate::widgets::{Label, LabelStyle};

/// Between cells, and around a cell's label.
const GAP: i32 = 8;

/// A row of destinations, one cell each: a [`Label`], its icon over its
/// title.
///
/// With [`on_select`](TabBar::on_select) every cell is a tap target and in
/// the focus order, and activating one sends `on_select(index)`. The
/// `selected` cell, if any, is marked with a bar along its top and a bold
/// title. It takes the width it is offered, split evenly with a gap between
/// cells, and is never shorter than the screen's bar.
///
/// ```rust
/// # use xpui::{IconRef, Label, TabBar};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Open(usize) }
/// # let (files, settings) = (IconRef::new(1), IconRef::new(2));
/// # let _: TabBar<Msg> =
/// TabBar::new([Label::new(files, "Files"), Label::new(settings, "Settings")], Some(0))
///     .on_select(Msg::Open)
/// # ;
/// ```
pub struct TabBar<M> {
    tabs: Vec<Label>,
    selected: Option<usize>,
    on_select: Option<fn(usize) -> M>,
    focused: Option<usize>,
    measured: Size,
}

impl<M> TabBar<M> {
    /// A cell for each of `items`, with cell `selected` marked as showing.
    pub fn new(items: impl IntoIterator<Item = Label>, selected: Option<usize>) -> Self {
        let tabs = items
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let font = match selected == Some(index) {
                    true => Font::ui_small().bold(),
                    false => Font::ui_small(),
                };
                label.style(LabelStyle::Vertical).title_font(font)
            })
            .collect();
        TabBar {
            tabs,
            selected,
            on_select: None,
            focused: None,
            measured: Size::ZERO,
        }
    }

    /// Sends `on_select(index)` for a tap on, or Confirm in, cell `index`.
    pub fn on_select(mut self, on_select: fn(usize) -> M) -> Self {
        self.on_select = Some(on_select);
        self
    }

    /// Cell `index`, for a bar at `origin`.
    fn cell(&self, origin: Point, index: usize) -> Rect {
        let count = self.tabs.len().max(1) as i32;
        let room = self.measured.width - (count - 1) * GAP;
        let edge = |cell: usize| origin.x + cell as i32 * room / count + cell as i32 * GAP;
        let left = edge(index);
        let right = edge(index + 1) - GAP;
        Rect::new(left, origin.y, right - left, self.measured.height)
    }
}

impl<M> View<M> for TabBar<M> {
    fn measure(&mut self, available: Size) {
        let count = self.tabs.len().max(1) as i32;
        let cell = Size::new(
            ((available.width - (count - 1) * GAP) / count - 2 * GAP).max(0),
            available.height,
        );
        let mut tallest = 0;
        for label in &mut self.tabs {
            View::<M>::measure(label, cell);
            tallest = tallest.max(View::<M>::size(label).height);
        }
        let height = (tallest + 2 * GAP).max(bar_height());
        self.measured = Size::new(available.width.max(0), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let width = self.measured.width;
        crate::describe!("tabs", Rect { origin, size: self.measured }, "",
            "count" => crate::host::inspect::Num::new(self.tabs.len() as i32).as_str(),
            "selected" => crate::host::inspect::Num::new(self.selected.map_or(-1, |index| index as i32)).as_str());
        Renderer::fill_rect_dither(Rect::new(origin.x, origin.y, width, 1), true);
        for (index, label) in self.tabs.iter().enumerate() {
            let cell = self.cell(origin, index);
            let size = View::<M>::size(label);
            let at = Point::new(
                cell.x() + (cell.width() - size.width) / 2,
                cell.y() + (cell.height() - size.height) / 2,
            );
            View::<M>::render(label, at);
            if self.selected == Some(index) {
                let mark = Rect::new(cell.x() + GAP, cell.y(), cell.width() - 2 * GAP, 3);
                Renderer::fill_rect(mark, true);
            }
            if self.focused == Some(index) {
                draw_ring(cell, Shape::Rounded(GAP / 2));
            }
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.focused = None;
        let Some(on_select) = self.on_select else {
            return;
        };
        for index in 0..self.tabs.len() {
            let cell = self.cell(origin, index);
            if out.declare(cell, InputMask::DEFAULT, Trigger::Message(on_select(index))) {
                self.focused = Some(index);
            }
        }
    }
}
