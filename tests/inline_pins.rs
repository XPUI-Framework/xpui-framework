//! The two conversions every padding goes through stay `#[inline(always)]`:
//! `.padding(8)`'s `From<i32> for Insets` and `padding_edges`' amounts. Out
//! of line, each costs apps that pad (the image build inlines little: 12 B
//! in lightsout, 44 B in home when they were measured).

const GEOMETRY: &str = include_str!("../src/geometry.rs");

/// The line after `#[inline(always)]`, for each one in the file.
fn always_inlined() -> Vec<&'static str> {
    let lines: Vec<&str> = GEOMETRY.lines().map(str::trim).collect();
    lines
        .windows(2)
        .filter(|pair| pair[0] == "#[inline(always)]")
        .map(|pair| pair[1])
        .collect()
}

#[test]
fn padding_amounts_are_always_inlined() {
    let inlined = always_inlined();
    for signature in [
        "fn from(value: i32) -> Self {",
        "pub(crate) const fn insets(self, amount: i32) -> Insets {",
    ] {
        assert!(
            inlined.contains(&signature),
            "`{signature}` lost #[inline(always)]: {inlined:?}"
        );
    }
}
