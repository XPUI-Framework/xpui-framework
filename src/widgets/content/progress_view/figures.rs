//! The figure after a bar: its percentage, as text.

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
pub(crate) fn percent_figure(percent: i32) -> &'static str {
    let percent = percent.clamp(0, 100) as usize;
    let (start, len) = match percent {
        0..10 => (2 * percent, 2),
        10..100 => (20 + 3 * (percent - 10), 3),
        _ => (290, 4),
    };
    FIGURES.get(start..start + len).unwrap_or("")
}
