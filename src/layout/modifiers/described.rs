//! A component's report of itself, for tests that read a screen by name.

#[cfg(feature = "inspect")]
use crate::geometry::{Point, Size};
#[cfg(feature = "inspect")]
use crate::view::{Element, Interactions, Node, Stacking};

/// What a component reports of itself with the `inspect` feature: its kind,
/// its label and its state. Without the feature it is empty, and
/// [`report`](crate::Modifiers::report) leaves the view as it was.
#[cfg(feature = "inspect")]
pub struct Report {
    kind: &'static str,
    label: alloc::string::String,
    states: alloc::vec::Vec<(&'static str, alloc::string::String)>,
    focus: bool,
    /// Whether `focused` is the index of the stop inside that holds focus.
    focus_index: bool,
    /// Whether this report stands for the whole view, its children's left out.
    whole: bool,
    /// A value control's value and range, the value following an open edit.
    value: Option<(i32, i32)>,
    /// Whether `state` reports what the keys are doing to the control.
    control: bool,
}

/// What a component reports of itself: nothing, without the `inspect` feature.
#[cfg(not(feature = "inspect"))]
pub struct Report;

impl Report {
    /// A component of `kind` (`button`, `badge`) labelled `label`.
    #[inline(always)]
    pub fn new(kind: &'static str, label: &str) -> Self {
        #[cfg(feature = "inspect")]
        return Report {
            kind,
            label: label.into(),
            states: alloc::vec::Vec::new(),
            focus: false,
            focus_index: false,
            whole: false,
            value: None,
            control: false,
        };
        #[cfg(not(feature = "inspect"))]
        {
            let _ = (kind, label);
            Report
        }
    }

    /// With `key` reported as `value`.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn state(mut self, key: &'static str, value: &str) -> Self {
        #[cfg(feature = "inspect")]
        self.states.push((key, value.into()));
        #[cfg(not(feature = "inspect"))]
        let _ = (key, value);
        self
    }

    /// Standing for the whole view: what the view's children report is left
    /// out, so a component built of `Text` and shapes reports as one thing.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn whole(mut self) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.whole = true;
        }
        self
    }

    /// No report, and none from the view's children: a component that
    /// reports nothing of itself, built of parts that would.
    #[inline(always)]
    pub fn none() -> Self {
        Report::new("", "").whole()
    }

    /// With `value` and `max` reported, for a value control: the value is
    /// the open edit's while the keys are on the control, since the screen
    /// is not told it until the edit is confirmed.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn value(mut self, value: i32, max: i32) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.value = Some((value, max));
        }
        #[cfg(not(feature = "inspect"))]
        let _ = (value, max);
        self
    }

    /// With `state` reported after the value, for a value control: `idle`,
    /// `focused` while the keys are on it, or `editing` while an edit is open
    /// on it.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn control_state(mut self) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.control = true;
        }
        self
    }

    /// With `focused` reported last, the index of the stop inside that holds
    /// the key focus, counted from 0, or `-1` while none does: which tab of
    /// a row of them, when each is one stop.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn focused_index(mut self) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.focus_index = true;
        }
        self
    }

    /// With `focused` reported last, `yes` while something inside holds the
    /// key focus.
    #[inline(always)]
    #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
    pub fn focus(mut self) -> Self {
        #[cfg(feature = "inspect")]
        {
            self.focus = true;
        }
        self
    }
}

/// A view and its report: built by [`report`](crate::Modifiers::report).
#[cfg(feature = "inspect")]
pub struct Described<V> {
    child: V,
    report: Report,
    focused: bool,
    /// Which stop inside holds focus, counted from the first inside.
    focused_at: Option<usize>,
    /// Whether the keys are on the control: focus inside it, or on the stop
    /// of a larger control it is part of.
    holds: bool,
    /// The open edit's value and whether one is open, when `holds`.
    edit: (Option<i32>, bool),
}

#[cfg(feature = "inspect")]
impl<V> Described<V> {
    pub(crate) fn new(child: V, report: Report) -> Self {
        Described {
            child,
            report,
            focused: false,
            focused_at: None,
            holds: false,
            edit: (None, false),
        }
    }
}

#[cfg(all(feature = "inspect", not(feature = "engine")))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Described<V> {}
#[cfg(feature = "inspect")]
impl<V: Node<M>, M> Node<M> for Described<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let report = &self.report;
        let mut states: alloc::vec::Vec<(&str, &str)> = report
            .states
            .iter()
            .map(|(key, value)| (*key, value.as_str()))
            .collect();
        let number = |value: i32| crate::host::inspect::Num::new(value);
        let (value, max) = match report.value {
            Some((value, max)) => (number(self.edit.0.unwrap_or(value)), number(max)),
            None => (number(0), number(0)),
        };
        if report.value.is_some() {
            states.push(("value", value.as_str()));
            states.push(("max", max.as_str()));
        }
        if report.control {
            let state = match (self.holds, self.edit.1) {
                (true, true) => "editing",
                (true, false) => "focused",
                (false, _) => "idle",
            };
            states.push(("state", state));
        }
        let at = number(self.focused_at.map_or(-1, |index| index as i32));
        if report.focus_index {
            states.push(("focused", at.as_str()));
        } else if report.focus {
            states.push(("focused", crate::host::inspect::yes(self.focused)));
        }
        let bounds = crate::geometry::Rect {
            origin,
            size: self.child.size(),
        };
        // A view that takes no room draws nothing, and is not there to read.
        if !report.kind.is_empty() && !bounds.size.is_empty() {
            crate::host::Renderer::describe(report.kind, bounds, &report.label, &states);
        }
        match report.whole {
            true => crate::host::inspect::silently(|| self.child.render(origin)),
            false => self.child.render(origin),
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let before = out.focusable_count();
        let outer = out.parent_focused();
        self.child.interactions(origin, out);
        self.focused = out.focus_within(before);
        // Focus is within from every stop up to the focused one: how many
        // stops past the first that holds is the focused one's index.
        self.focused_at = self.focused.then(|| {
            (1..)
                .take_while(|step| out.focus_within(before + step))
                .count()
        });
        self.holds = outer || self.focused;
        self.edit = match self.holds {
            true => (out.editing_value(), out.is_editing()),
            false => (None, false),
        };
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(all(feature = "inspect", not(feature = "engine")))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Described<V> {}
#[cfg(feature = "inspect")]
impl<V: Node<M>, M> Element<M> for Described<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

#[cfg(all(test, feature = "inspect"))]
mod tests {
    use super::Report;
    use crate::Element;
    use crate::geometry::{Point, Size};
    use crate::layout::Modifiers;
    use crate::testing::{self, Node};
    use crate::widgets::Text;

    /// The kind and label of every report drawn by `view`, in order.
    fn reported(view: impl Element<()>) -> Vec<(String, String)> {
        testing::install();
        testing::reset();
        let mut node = testing::lower(view);
        node.measure(Size::new(200, 200));
        node.render(Point::ORIGIN);
        testing::reports()
            .into_iter()
            .map(|report| (report.kind, report.label))
            .collect()
    }

    fn pair(kind: &str, label: &str) -> (String, String) {
        (kind.into(), label.into())
    }

    /// A plain report adds itself before what its children report.
    #[test]
    fn a_report_comes_before_its_childrens() {
        let tile =
            vstack![0; Text::new("Pages"), Text::new("42")].report(Report::new("tile", "Pages"));
        let kinds: Vec<String> = reported(tile).into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, ["tile", "text", "text"]);
    }

    /// A whole report stands for its view: its children's are left out, and
    /// a neighbour after it reports again.
    #[test]
    fn a_whole_report_leaves_out_its_childrens_and_only_theirs() {
        let tile = vstack![0; Text::new("Pages"), Text::new("42")]
            .report(Report::new("tile", "Pages").whole());
        let after = Text::new("after");
        let kinds = reported(vstack![0; tile, after]);
        assert_eq!(kinds[0], pair("tile", "Pages"));
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert_eq!(kinds[1].1, "after");
    }

    /// The index of the stop inside that holds the focus, or -1 while none
    /// does, whichever stop of the screen's the focus is on.
    #[test]
    fn a_focused_index_counts_the_stops_inside() {
        let focused = |focus: usize| {
            testing::install();
            testing::reset();
            let row = hstack![0; Text::new("x").on_tap(0u8), Text::new("a").on_tap(1), Text::new("b").on_tap(2)]
                .report(Report::new("tabs", "").focused_index());
            let mut node = testing::lower(vstack![0; Text::new("before").on_tap(9u8), row]);
            node.measure(Size::new(200, 200));
            node.interactions(Point::ORIGIN, &mut crate::Interactions::new(focus));
            node.render(Point::ORIGIN);
            let tabs = testing::reports()
                .into_iter()
                .find(|r| r.kind == "tabs")
                .unwrap();
            tabs.props.last().unwrap().1.clone()
        };
        assert_eq!(focused(0), "-1", "on the stop before the row");
        assert_eq!(focused(1), "0");
        assert_eq!(focused(3), "2");
        assert_eq!(focused(4), "-1", "past the row");
    }

    /// No report at all: neither the view's own nor its children's.
    #[test]
    fn report_none_reports_nothing_from_inside() {
        let rule = vstack![0; Text::new("hidden")].report(Report::none());
        assert_eq!(reported(rule), []);
    }
}
