//! What a shown popup keeps, and how it draws its bar: nothing but where it
//! sits without one, the whole popup, to draw again, with one.

use super::sealed::Bar;
use super::{BAR, Drawn, put_up};
use crate::geometry::Rect;
use crate::host::{Ink, Renderer, Shape};
use crate::layout::Alignment2D;
use crate::widgets::Text;

impl Bar for () {
    type Kept<'a> = Alignment2D;

    fn keep(popup: Drawn<'_, ()>) -> Alignment2D {
        popup.alignment
    }

    fn retitle<'a>(kept: &mut Alignment2D, text: Text<'a>) {
        let (alignment, progress, cancel) = (*kept, (), ());
        put_up(&mut Drawn {
            text,
            alignment,
            progress,
            cancel,
        });
    }

    fn draw(&self, panel: Rect, label: &str, _bar: Rect) {
        crate::describe!("popup", panel, label);
        let _ = (panel, label);
    }
}

impl Bar for u32 {
    type Kept<'a> = Drawn<'a, u32>;

    fn keep(popup: Drawn<'_, u32>) -> Drawn<'_, u32> {
        popup
    }

    fn retitle<'a>(kept: &mut Drawn<'a, u32>, text: Text<'a>) {
        kept.text = text;
        put_up(kept);
    }

    fn draw(&self, panel: Rect, label: &str, bar: Rect) {
        crate::describe!("popup", panel, label,
            "progress" => crate::host::inspect::Num::new(*self as i32).as_str());
        let _ = (panel, label);
        // The whole track outlined, then the share filled, both in paper.
        Renderer::stroke_shape(bar, Shape::Rect, 1, Ink::White);
        let filled = bar.width() * (*self as i32) / 100;
        Renderer::fill_rect(Rect::new(bar.x(), bar.y(), filled, BAR), false);
    }
}
