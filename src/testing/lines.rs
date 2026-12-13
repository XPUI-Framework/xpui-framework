//! A draw op as one line of a snapshot, and a frame as a golden file's body.

use alloc::string::String;

use super::ops::{DrawOp, RectKind};
use crate::geometry::Rect;
use crate::host::{ControlState, FontStyle, Ink, Shape};

impl RectKind {
    fn label(self) -> &'static str {
        match self {
            RectKind::Filled => "filled",
            RectKind::Stroked => "stroked",
            RectKind::Dither => "dither",
            RectKind::Scrim => "scrim",
        }
    }
}

fn style_label(style: FontStyle) -> &'static str {
    match style {
        FontStyle::Regular => "regular",
        FontStyle::Bold => "bold",
        FontStyle::Italic => "italic",
        FontStyle::BoldItalic => "bold-italic",
    }
}

/// An ink as a snapshot suffix: nothing for black, the default.
fn ink_label(ink: Ink) -> &'static str {
    match ink {
        Ink::Black => "",
        Ink::White => " white",
        Ink::Grey => " grey",
        Ink::LightGrey => " light-grey",
    }
}

fn shape_label(shape: Shape) -> String {
    match shape {
        Shape::Rect => String::from("rect"),
        Shape::Rounded(radius) => alloc::format!("rounded={radius}"),
        Shape::Capsule => String::from("capsule"),
        Shape::Circle => String::from("circle"),
    }
}

/// A rect as `(x,y WxH)`, the shape every line in a snapshot uses.
fn rect_text(rect: Rect) -> String {
    alloc::format!(
        "({},{} {}x{})",
        rect.x(),
        rect.y(),
        rect.width(),
        rect.height()
    )
}

fn quoted(text: &str) -> String {
    // Escaping keeps one op on one line even if a screen draws a newline, and
    // keeps a quote in the content from ending the field early.
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn optional(text: &Option<String>) -> String {
    match text {
        Some(text) => quoted(text),
        None => String::from("-"),
    }
}

impl DrawOp {
    /// One line of a snapshot.
    ///
    /// Deliberately flat and readable rather than serialised: the point of a
    /// golden file is that a reviewer can see what changed in the diff without
    /// running anything.
    pub fn to_line(&self) -> String {
        match self {
            DrawOp::Clear => String::from("clear"),
            DrawOp::Text {
                origin,
                text,
                font,
                style,
                ink,
            } => {
                let mut line = alloc::format!(
                    "text        ({},{}) {} font={} {}",
                    origin.x,
                    origin.y,
                    quoted(text),
                    font,
                    style_label(*style)
                );
                if *ink != Ink::Black {
                    line.push_str(ink_label(*ink));
                }
                line
            }
            DrawOp::Shape {
                rect,
                shape,
                stroke,
                ink,
            } => {
                let how = match stroke {
                    Some(width) => alloc::format!("stroke={width}"),
                    None => String::from("fill"),
                };
                alloc::format!(
                    "shape       {} {} {}{}",
                    rect_text(*rect),
                    shape_label(*shape),
                    how,
                    ink_label(*ink)
                )
            }
            DrawOp::ThickLine {
                from,
                to,
                width,
                ink,
            } => alloc::format!(
                "line        ({},{}) -> ({},{}) width={}{}",
                from.x,
                from.y,
                to.x,
                to.y,
                width,
                ink_label(*ink)
            ),
            DrawOp::Triangle { corners, ink } => {
                let [first, second, third] = corners;
                alloc::format!(
                    "triangle    ({},{}) ({},{}) ({},{}){}",
                    first.x,
                    first.y,
                    second.x,
                    second.y,
                    third.x,
                    third.y,
                    ink_label(*ink)
                )
            }
            DrawOp::Rect { rect, kind, black } => {
                let mut line = alloc::format!("rect        {} {}", rect_text(*rect), kind.label());
                if matches!(kind, RectKind::Filled) && !black {
                    line.push_str(" background");
                }
                if matches!(kind, RectKind::Dither) && *black {
                    line.push_str(" light");
                }
                line
            }
            DrawOp::Line { from, to } => {
                alloc::format!("line        ({},{}) -> ({},{})", from.x, from.y, to.x, to.y)
            }
            DrawOp::Image {
                origin,
                size,
                bytes,
            } => alloc::format!(
                "image       ({},{}) {}x{} bytes={}",
                origin.x,
                origin.y,
                size.width,
                size.height,
                bytes
            ),
            DrawOp::Icon { origin, icon } => alloc::format!(
                "icon        ({},{}) kind={} variant={} size={}",
                origin.x,
                origin.y,
                icon.kind,
                icon.variant,
                icon.size
            ),
            DrawOp::Clip(Some(rect)) => alloc::format!("clip        {}", rect_text(*rect)),
            DrawOp::Clip(None) => String::from("clip        none"),
            DrawOp::Header { title, subtitle } => alloc::format!(
                "header      title={} subtitle={}",
                optional(title),
                optional(subtitle)
            ),
            DrawOp::SubHeader { rect, label, right } => alloc::format!(
                "sub-header  {} {} right={}",
                rect_text(*rect),
                quoted(label),
                optional(right)
            ),
            DrawOp::Hints(slots) => alloc::format!(
                "hints       back={} confirm={} previous={} next={}",
                optional(&slots[0]),
                optional(&slots[1]),
                optional(&slots[2]),
                optional(&slots[3])
            ),
            DrawOp::ProgressBar {
                rect,
                current,
                total,
            } => alloc::format!("progress    {} {}/{}", rect_text(*rect), current, total),
            DrawOp::Slider {
                rect,
                value,
                max,
                state,
            } => {
                let mode = match state {
                    ControlState::Idle => "",
                    ControlState::Focused => " focused",
                    ControlState::Editing => " editing",
                };
                alloc::format!("slider      {} {}/{}{}", rect_text(*rect), value, max, mode)
            }
            DrawOp::ScrollIndicator {
                rect,
                content,
                visible,
                offset,
            } => alloc::format!(
                "scrollbar   {} content={} visible={} offset={}",
                rect_text(*rect),
                content,
                visible,
                offset
            ),
            DrawOp::List {
                rect,
                selected,
                rows,
            } => {
                let mut line = alloc::format!(
                    "list        {} rows={} selected={}",
                    rect_text(*rect),
                    rows.len(),
                    selected
                );
                for (index, cells) in rows.iter().enumerate() {
                    line.push_str(&alloc::format!(
                        "\n  row {index}  title={} subtitle={} value={}",
                        optional(&cells[0]),
                        optional(&cells[1]),
                        optional(&cells[2])
                    ));
                }
                line
            }
            DrawOp::OptionPopup {
                title,
                selected,
                options,
            } => {
                let mut line = alloc::format!(
                    "option_popup {} options={} selected={}",
                    quoted(title),
                    options.len(),
                    selected
                );
                for (index, option) in options.iter().enumerate() {
                    line.push_str(&alloc::format!("\n  option {index}  {}", optional(option)));
                }
                line
            }
        }
    }
}

/// Every op as text, one per line, which is exactly a golden file's body.
pub fn render(ops: &[DrawOp]) -> String {
    let mut out = String::new();
    for op in ops {
        out.push_str(&op.to_line());
        out.push('\n');
    }
    out
}
