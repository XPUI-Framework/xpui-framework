//! A row of destinations along the bottom of a screen.

use alloc::vec::Vec;

use crate::geometry::Insets;
use crate::host::{Font, Ink, Shape};
use crate::layout::{
    Cells, Description, INFINITY, LazyRow, Modifiers, NATURAL, Padding, RING_REACH, Tappable,
    VStack,
};
use crate::view::View;
use crate::widgets::controls::bar_height;
use crate::widgets::{Divider, Label, LabelStyle, Rectangle};

/// Between cells, and around a cell's label.
const GAP: i32 = 8;

/// How tall the selected cell's mark is, over the bar's line.
const MARK: i32 = 3;

/// How far a cell's focus may reach round it: in from the top, 2 pixels
/// clear of the selected cell's mark; out at the sides; and no lower than
/// the cell, so a tab bar at the panel's foot keeps its ring off the edge.
const REACH: Insets = Insets {
    top: -(MARK + 2),
    right: RING_REACH,
    bottom: 0,
    left: RING_REACH,
};

/// Round a cell's label: above it, room for the mark, the ring 3 pixels
/// wide and 2 clear either side of it; the same `GAP * 2` in all.
const ROOM: Insets = Insets {
    top: MARK + 2 + 3 + 2,
    right: GAP,
    bottom: GAP * 2 - (MARK + 2 + 3 + 2),
    left: GAP,
};

/// A row of destinations, one cell each: a [`Label`], its icon over its
/// title.
///
/// With [`on_select`](TabBar::on_select) every cell is a tap target and in
/// the focus order, and activating one sends the message for its index. The
/// `selected` cell, if any, is marked with a bar along its top; its title
/// keeps the weight of the others, so a long one is cut no sooner when it is
/// selected. It takes the width it is offered, split evenly with a gap between
/// cells, and is never shorter than the screen's bar.
///
/// ```rust
/// # use xpui::{IconRef, Label, TabBar};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Open(usize) }
/// # let (files, settings) = (IconRef::new(1), IconRef::new(2));
/// # let _: TabBar<'_, Msg> =
/// TabBar::new([Label::new(files, "Files"), Label::new(settings, "Settings")], Some(0))
///     .on_select(Msg::Open)
/// # ;
/// ```
pub struct TabBar<'a, M> {
    /// Each cell's label, styled.
    tabs: Vec<Label<'a, M>>,
    selected: Option<usize>,
    /// What a cell sends, from `on_select`.
    on_cell: Option<fn(usize) -> M>,
}

impl<'a, M> TabBar<'a, M> {
    /// A cell for each of `items`, with cell `selected` marked as showing.
    pub fn new(items: impl IntoIterator<Item = Label<'a, M>>, selected: Option<usize>) -> Self
    where
        M: 'static,
    {
        let tabs = items
            .into_iter()
            .map(|label| {
                label
                    .style(LabelStyle::Vertical)
                    .title_font(Font::ui_small())
            })
            .collect();
        TabBar {
            tabs,
            selected,
            on_cell: None,
        }
    }

    /// Sends `on_select(index)` for a tap on, or Confirm in, cell `index`.
    pub fn on_select(mut self, on_select: fn(usize) -> M) -> Self {
        self.on_cell = Some(on_select);
        self
    }

    /// Sends `on_touch(index)` for cell `index`:
    /// [`on_select`](TabBar::on_select), under its old name.
    ///
    /// A tap selects, then acts, on every board, and the keys reach every
    /// cell, so the two are one.
    #[deprecated(note = "use `on_select`, now the same: a tap selects, then acts, on every board")]
    pub fn on_touch(self, on_touch: fn(usize) -> M) -> Self {
        self.on_select(on_touch)
    }
}

impl<M: Clone + 'static> View<M> for TabBar<'_, M> {
    fn body(self) -> impl View<M> {
        let count = self.tabs.len();
        let report = report(count, self.selected);
        // A cell is composed each time the row measures, walks or draws it,
        // and dropped after: the bar keeps its labels, not its cells. The
        // row is never shorter than the screen's bar.
        let row = LazyRow::new(self, count, GAP, bar_height());
        let line = Divider::new().ink(Ink::Grey).describe(Description::none());
        // The cells start on the line, so a selected cell's mark covers it.
        VStack::with_room(-1, 2)
            .push(line)
            .push(row)
            .describe(report)
    }
}

impl<M: Clone + 'static> Cells<M> for TabBar<'_, M> {
    #[inline(never)]
    fn cell(&mut self, index: usize) -> impl View<M> + '_ {
        let (selected, on_cell) = (self.selected, self.on_cell);
        let label = self.tabs.get_mut(index);
        // A cell is its share of the row, its label in the middle: a label
        // wider than that overflows it either side.
        let cell = Padding::new(label.map(Label::stacked), ROOM)
            .frame(NATURAL.min_width(0).max_width(INFINITY));
        // The selected cell's mark: a bar along its top, in from its sides.
        let mark = (selected == Some(index)).then(|| {
            Rectangle::new()
                .fill(Ink::Black)
                .frame(NATURAL.height(MARK))
                .padding_edges(crate::Edges::HORIZONTAL, GAP)
                .describe(Description::none())
        });
        // The cell starts where the mark does, so the mark lies over it.
        let column = VStack::with_room(-MARK, 1 + mark.is_some() as usize).push(mark);
        match on_cell {
            Some(on_cell) => column.push(
                Tappable::new(cell, on_cell(index))
                    .focus_ring()
                    .shape(Shape::Rounded(GAP / 2))
                    .reach(REACH)
                    .reported(false),
            ),
            None => column.push(cell),
        }
    }
}

/// What the bar reports: kind `tabs`, its `count`, the `selected` cell and
/// the `focused` one, `-1` for none.
fn report(count: usize, selected: Option<usize>) -> Description {
    #[cfg(feature = "inspect")]
    {
        let number = |value: i32| crate::host::inspect::Num::new(value);
        let count = number(count as i32);
        let selected = number(selected.map_or(-1, |index| index as i32));
        Description::new("tabs", "")
            .state("count", count.as_str())
            .state("selected", selected.as_str())
            .focused_index()
    }
    #[cfg(not(feature = "inspect"))]
    {
        let _ = (count, selected);
        Description::new("tabs", "")
    }
}
