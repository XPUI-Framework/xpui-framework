//! A row of destinations along the bottom of a screen.

use alloc::vec::Vec;

use crate::geometry::Insets;
use crate::host::{Font, Ink, Shape};
use crate::layout::{Alignment, HStack, Modifiers, Padding, RING_REACH, Report, Tappable, VStack};
use crate::view::{Element, InputMask, View};
use crate::widgets::controls::bar_height;
use crate::widgets::{Divider, Label, LabelStyle, Rectangle};

/// Between cells, and around a cell's label.
const GAP: i32 = 8;

/// How tall the selected cell's mark is, over the bar's line.
const MARK: i32 = 3;

/// How far a cell's focus may reach round it: 2 pixels clear of the bar's
/// line along the top, the usual room elsewhere.
const REACH: Insets = Insets {
    top: -3,
    right: RING_REACH,
    bottom: RING_REACH,
    left: RING_REACH,
};

/// A row of destinations, one cell each: a [`Label`], its icon over its
/// title.
///
/// With [`on_select`](TabBar::on_select) every cell is a tap target and in
/// the focus order, and activating one sends `on_select(index)`; with
/// [`on_touch`](TabBar::on_touch) the cells are tap targets only. The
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
    /// Each cell's label, lowered, with the room round it.
    tabs: Vec<Padding<'static, M>>,
    selected: Option<usize>,
    /// What a cell sends, from `on_select` or `on_touch`.
    on_cell: Option<fn(usize) -> M>,
    /// What a cell accepts: a tap and the focus, or a tap alone.
    mask: InputMask,
}

impl<M> TabBar<M> {
    /// A cell for each of `items`, with cell `selected` marked as showing.
    pub fn new(items: impl IntoIterator<Item = Label<M>>, selected: Option<usize>) -> Self
    where
        M: 'static,
    {
        let tabs = items
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let font = match selected == Some(index) {
                    true => Font::ui_small().bold(),
                    false => Font::ui_small(),
                };
                let label = label.style(LabelStyle::Vertical).title_font(font);
                Padding::all(label, GAP)
            })
            .collect();
        TabBar {
            tabs,
            selected,
            on_cell: None,
            mask: InputMask::DEFAULT,
        }
    }

    /// Sends `on_select(index)` for a tap on, or Confirm in, cell `index`.
    ///
    /// The last of this and [`on_touch`](TabBar::on_touch) called wins.
    pub fn on_select(mut self, on_select: fn(usize) -> M) -> Self {
        self.on_cell = Some(on_select);
        self.mask = InputMask::DEFAULT;
        self
    }

    /// Sends `on_touch(index)` for a tap on cell `index`, **without** joining
    /// the focus order: for a screen whose keys move something else, so no
    /// cell holds a focus ring the keys never move.
    ///
    /// The last of this and [`on_select`](TabBar::on_select) called wins.
    pub fn on_touch(mut self, on_touch: fn(usize) -> M) -> Self {
        self.on_cell = Some(on_touch);
        self.mask = InputMask::TAP;
        self
    }
}

impl<M: Clone + 'static> View for TabBar<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        let report = report(self.tabs.len(), self.selected);
        let (selected, on_cell, mask) = (self.selected, self.on_cell, self.mask);
        let cells = self
            .tabs
            .into_iter()
            .enumerate()
            .map(move |(index, label)| {
                // A cell is its share of the row, its label in the middle: a
                // label wider than that overflows it either side.
                let cell = label
                    .fill_width(Alignment::Center)
                    .compressible(Alignment::Center);
                // The selected cell's mark: a bar along its top, in from its sides.
                let mark = (selected == Some(index)).then(|| {
                    Rectangle::new()
                        .fill(Ink::Black)
                        .frame(0, MARK)
                        .padding_edges(Insets::symmetric(GAP, 0))
                        .report(Report::none())
                });
                // The cell starts where the mark does, so the mark lies over it.
                let column = VStack::new(-MARK).push_some(mark);
                let column = match on_cell {
                    Some(on_cell) => column.push(
                        Tappable::masked(cell, on_cell(index), mask)
                            .focus_ring()
                            .shape(Shape::Rounded(GAP / 2))
                            .reach(REACH)
                            .reported(false),
                    ),
                    None => column.push(cell),
                };
                column.flexible()
            });
        let row = HStack::new(GAP)
            .align(Alignment::Center)
            .extend(cells)
            // Never shorter than the screen's bar.
            .frame_min(0, bar_height());
        let line = Divider::new().ink(Ink::Grey).report(Report::none());
        // The cells start on the line, so a selected cell's mark covers it.
        VStack::new(-1).push(line).push(row).report(report)
    }
}

/// What the bar reports: kind `tabs`, its `count`, the `selected` cell and
/// the `focused` one, `-1` for none.
fn report(count: usize, selected: Option<usize>) -> Report {
    #[cfg(feature = "inspect")]
    {
        let number = |value: i32| crate::host::inspect::Num::new(value);
        let count = number(count as i32);
        let selected = number(selected.map_or(-1, |index| index as i32));
        Report::new("tabs", "")
            .state("count", count.as_str())
            .state("selected", selected.as_str())
            .focused_index()
    }
    #[cfg(not(feature = "inspect"))]
    {
        let _ = (count, selected);
        Report::new("tabs", "")
    }
}
