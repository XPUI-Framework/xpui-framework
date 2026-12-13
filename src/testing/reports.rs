//! What components reported as they rendered (`inspect` feature), recorded by
//! the fake host so a test can read a screen by name.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::geometry::Rect;

/// One component's report: what it is, where, its label and its state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Described {
    /// `text`, `button`, `toggle`...
    pub kind: String,
    /// Where it drew.
    pub rect: Rect,
    /// Its words, or empty.
    pub label: String,
    /// Its state, `key=value`, in the order reported.
    pub props: Vec<(String, String)>,
}

impl Described {
    /// The value of `key`, if reported.
    pub fn prop(&self, key: &str) -> Option<&str> {
        self.props
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

thread_local! {
    static REPORTS: RefCell<Vec<Described>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn record(kind: &str, rect: Rect, label: &str, props: &[(&str, &str)]) {
    let report = Described {
        kind: kind.to_string(),
        rect,
        label: label.to_string(),
        props: props
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
    };
    REPORTS.with(|reports| reports.borrow_mut().push(report));
}

pub(super) fn clear() {
    REPORTS.with(|reports| reports.borrow_mut().clear());
}

/// Every report made since the last [`reset`](super::reset), in render order.
pub fn descriptions() -> Vec<Described> {
    REPORTS.with(|reports| reports.borrow().clone())
}
