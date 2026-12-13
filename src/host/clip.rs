//! The clip stack [`Renderer`] keeps for nested clipping views.

use super::Renderer;
// A linked host is a struct, not `dyn Host`, so its methods need the trait.
#[cfg(xpui_static_host)]
use super::Surface;
use crate::geometry::Rect;

impl Renderer {
    drawing! {
        /// Confines drawing to `rect`, inside whatever clip is already set.
        ///
        /// Pair every call with [`Renderer::clear_clip`]. Clips nest: the host is
        /// given `rect` intersected with the clip in force, so a clipping view
        /// inside a scroll view cannot draw past either. A rect that misses the
        /// outer clip entirely confines drawing to nothing.
        ///
        /// Eight deep are remembered, on a fixed stack with no allocation. A clip
        /// past the eighth still applies, intersected with the eighth, and clearing
        /// it restores the eighth.
        fn clip(rect: Rect) {
            let depth = clips::depth();
            let effective = match depth.min(CLIP_DEPTH) {
                0 => rect,
                remembered => intersection(rect, clips::get(remembered - 1)),
            };
            if depth < CLIP_DEPTH {
                clips::put(depth, effective);
            }
            clips::set_depth(depth.saturating_add(1));
            super::current().set_clip(Some(effective))
        }
    }

    drawing! {
        /// Lifts the innermost clip, restoring the one it was set inside.
        ///
        /// With no clip outside it, the host's clip is lifted entirely. A call with
        /// no clip set lifts the host's clip and is otherwise ignored.
        fn clear_clip() {
            let depth = clips::depth().saturating_sub(1);
            clips::set_depth(depth);
            let outer = match depth.min(CLIP_DEPTH) {
                0 => None,
                remembered => Some(clips::get(remembered - 1)),
            };
            super::current().set_clip(outer)
        }
    }
}

/// What of `rect` the clip in force shows, or `None` when it hides all of
/// it: what scrolled out of sight is not there to read, so it is not
/// reported, and a rect the clip cuts is reported as far as it shows, so a
/// test never finds or taps the part off screen.
#[cfg(feature = "inspect")]
pub(super) fn shown(rect: Rect) -> Option<Rect> {
    match clips::depth().min(CLIP_DEPTH) {
        0 => Some(rect),
        remembered => {
            let shown = intersection(rect, clips::get(remembered - 1));
            (!shown.size.is_empty()).then_some(shown)
        }
    }
}

/// How many nested clips [`Renderer`] remembers.
const CLIP_DEPTH: usize = 8;

/// What two rects share; zero-sized where they do not meet.
fn intersection(first: Rect, second: Rect) -> Rect {
    let left = first.x().max(second.x());
    let top = first.y().max(second.y());
    let right = first.right().min(second.right());
    let bottom = first.bottom().min(second.bottom());
    Rect::new(left, top, (right - left).max(0), (bottom - top).max(0))
}

/// The clip stack on a device: one thread, one panel, fixed storage. Load and
/// store only, which both targets have.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod clips {
    use core::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

    use super::CLIP_DEPTH;
    use crate::geometry::Rect;

    static DEPTH: AtomicUsize = AtomicUsize::new(0);
    /// x, y, width and height of each remembered clip, in nesting order.
    static EDGES: [AtomicI32; CLIP_DEPTH * 4] = [const { AtomicI32::new(0) }; CLIP_DEPTH * 4];

    pub(super) fn depth() -> usize {
        DEPTH.load(Ordering::Relaxed)
    }

    pub(super) fn set_depth(depth: usize) {
        DEPTH.store(depth, Ordering::Relaxed);
    }

    pub(super) fn get(level: usize) -> Rect {
        let edge = |index: usize| EDGES[level * 4 + index].load(Ordering::Relaxed);
        Rect::new(edge(0), edge(1), edge(2), edge(3))
    }

    pub(super) fn put(level: usize, rect: Rect) {
        let values = [rect.x(), rect.y(), rect.width(), rect.height()];
        for (index, value) in values.into_iter().enumerate() {
            EDGES[level * 4 + index].store(value, Ordering::Relaxed);
        }
    }
}

/// **Thread-local under test**, for the reason `value_mode` gives: cases run
/// on parallel threads, and a clip one case set would confine another's frame.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod clips {
    use core::cell::Cell;

    use super::CLIP_DEPTH;
    use crate::geometry::{Point, Rect, Size};

    const NONE: Rect = Rect {
        origin: Point::ORIGIN,
        size: Size::ZERO,
    };

    thread_local! {
        static DEPTH: Cell<usize> = const { Cell::new(0) };
        static STACK: Cell<[Rect; CLIP_DEPTH]> = const { Cell::new([NONE; CLIP_DEPTH]) };
    }

    pub(super) fn depth() -> usize {
        DEPTH.with(Cell::get)
    }

    pub(super) fn set_depth(depth: usize) {
        DEPTH.with(|cell| cell.set(depth));
    }

    pub(super) fn get(level: usize) -> Rect {
        STACK.with(|stack| stack.get()[level])
    }

    pub(super) fn put(level: usize, rect: Rect) {
        STACK.with(|stack| {
            let mut rects = stack.get();
            rects[level] = rect;
            stack.set(rects);
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::Rect;
    use crate::host::Renderer;
    use crate::testing;

    /// What the clip hides entirely is not reported: a row scrolled out of a
    /// scroll view is not there to read, and dessen would report it at 0,0
    /// with no size. A row the clip only cuts is reported as far as the clip
    /// shows it, so a test taps its middle on screen; anything once the clip
    /// is lifted is reported whole.
    #[cfg(feature = "inspect")]
    #[test]
    fn what_the_clip_hides_is_not_reported() {
        testing::install();
        testing::reset();
        Renderer::clip(Rect::new(0, 100, 200, 100));
        for (label, top) in [("above", 20), ("cut", 80), ("inside", 120), ("below", 200)] {
            Renderer::describe("row", Rect::new(0, top, 200, 40), label, &[]);
        }
        Renderer::clear_clip();
        Renderer::describe("row", Rect::new(0, 20, 200, 40), "unclipped", &[]);

        let reports: alloc::vec::Vec<_> = testing::descriptions()
            .into_iter()
            .map(|report| (report.label, report.rect))
            .collect();
        assert_eq!(
            reports,
            [
                ("cut".into(), Rect::new(0, 100, 200, 20)),
                ("inside".into(), Rect::new(0, 120, 200, 40)),
                ("unclipped".into(), Rect::new(0, 20, 200, 40)),
            ]
        );
    }

    #[test]
    fn an_inner_clip_stays_inside_the_outer_and_gives_it_back() {
        testing::install();
        testing::reset();
        let outer = Rect::new(0, 60, 480, 700);

        Renderer::clip(outer);
        Renderer::clip(Rect::new(16, 40, 200, 100));
        Renderer::clear_clip();
        Renderer::clear_clip();

        assert_eq!(
            testing::clips(),
            [
                Some(outer),
                Some(Rect::new(16, 60, 200, 80)),
                Some(outer),
                None
            ],
            "clearing the inner clip must restore the outer, not lift both"
        );
    }

    #[test]
    fn a_clip_outside_the_outer_confines_to_nothing() {
        testing::install();
        testing::reset();
        Renderer::clip(Rect::new(0, 0, 100, 100));
        Renderer::clip(Rect::new(200, 200, 50, 50));
        Renderer::clear_clip();
        Renderer::clear_clip();

        let inner = testing::clips()[1].expect("a clip, not a lift");
        assert_eq!((inner.width(), inner.height()), (0, 0));
    }

    #[test]
    fn a_clip_past_the_depth_stays_inside_the_deepest_remembered() {
        testing::install();
        testing::reset();
        let nested = |level: i32| Rect::new(level, level, 100 - 2 * level, 100 - 2 * level);
        for level in 0..10 {
            Renderer::clip(nested(level));
        }
        for _ in 0..10 {
            Renderer::clear_clip();
        }

        let clips = testing::clips();
        assert_eq!(
            &clips[..10],
            (0..10).map(|level| Some(nested(level))).collect::<Vec<_>>()
        );
        assert_eq!(
            clips[10],
            Some(nested(7)),
            "clearing the tenth restores the eighth: the ninth was never remembered"
        );
        assert_eq!(clips[11], Some(nested(7)), "clearing the ninth, the eighth");
        assert_eq!(
            clips[12],
            Some(nested(6)),
            "and below it, the stack is exact"
        );
        assert_eq!(clips[19], None);
    }

    #[test]
    fn an_unmatched_clear_lifts_the_clip_and_is_forgotten() {
        testing::install();
        testing::reset();
        let rect = Rect::new(0, 0, 50, 50);
        Renderer::clear_clip();
        Renderer::clip(rect);
        Renderer::clear_clip();
        assert_eq!(testing::clips(), [None, Some(rect), None]);
    }
}
