//! What `.frame(..)` takes: a [`Frame`] value, written as a struct, built
//! by its methods, or by [`frame!`](crate::frame!).
//!
//! The three are SwiftUI's `frame(width:height:minWidth:maxWidth:...)`. The
//! methods and the macro carry what the frame needs in their type, so a
//! frame that only fixes a size links only the fixed layout; a struct
//! written out is checked when it is built.

use super::framed::{Bounded, Fixed, Framed, Kind, Literal};
use crate::layout::Alignment2D;

/// A bound beyond any screen, SwiftUI's `.infinity`.
///
/// `max_width: INFINITY` takes all the width a frame is offered, and a scroll
/// view offers it as the height of content that may be as tall as it likes.
/// Large enough that nothing real reaches it, small enough that a stack can
/// add several of them without leaving `i32`.
pub const INFINITY: i32 = 1 << 24;

/// A field left unset. Any negative value reads as unset.
const UNSET: i32 = -1;

/// The room for fields added later: only XPUI can make one, so a [`Frame`]
/// written out ends with `..NATURAL`, and a new field breaks no app.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest(());

/// A frame's sizes in pixels, SwiftUI's `frame(...)` arguments as one value.
///
/// A negative field is unset. `width` and `height` fix an axis and beat its
/// least and most; zero is zero. A least above a most is a mistake a debug
/// build panics on when the frame is laid out. Write it out, ending with `..NATURAL`, or
/// build it from [`NATURAL`] with the methods of the same names:
///
/// ```rust
/// use xpui::prelude::*;
/// use xpui::testing::Node;
/// use xpui::{Alignment2D, Size};
///
/// # xpui::testing::install();
/// let written = Frame { max_width: 120, alignment: Alignment2D::LEADING, ..NATURAL };
/// let built = NATURAL.max_width(120).alignment(Alignment2D::LEADING);
/// let labelled = frame!(max_width: 120, alignment: Alignment2D::LEADING);
///
/// let offered = Size::new(480, 800);
/// let mut one = Modifiers::<()>::frame(Text::new("Dune"), written);
/// let mut two = Modifiers::<()>::frame(Text::new("Dune"), built);
/// let mut three = Modifiers::<()>::frame(Text::new("Dune"), labelled);
/// Node::<()>::measure(&mut one, offered);
/// Node::<()>::measure(&mut two, offered);
/// Node::<()>::measure(&mut three, offered);
/// assert_eq!(Node::<()>::size(&one), Size::new(120, Node::<()>::size(&two).height));
/// assert_eq!(Node::<()>::size(&two), Node::<()>::size(&three));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Exactly `width` wide.
    pub width: i32,
    /// Exactly `height` tall.
    pub height: i32,
    /// At least `min_width` wide.
    pub min_width: i32,
    /// At most `max_width` wide; [`INFINITY`] takes all the width offered.
    pub max_width: i32,
    /// At least `min_height` tall.
    pub min_height: i32,
    /// At most `max_height` tall; [`INFINITY`] takes all the height
    /// offered.
    pub max_height: i32,
    /// The child placed by `alignment` in a frame of another size.
    pub alignment: Alignment2D,
    #[doc(hidden)]
    pub rest: Rest,
}

/// Every size unset and the child centred: a frame that changes nothing,
/// where the builder starts and how a written-out [`Frame`] ends.
///
/// A written-out frame needs it:
///
/// ```compile_fail,E0063
/// use xpui::prelude::*;
/// use xpui::Alignment2D;
///
/// let square = Frame { width: 44, height: 44, min_width: -1, max_width: -1, min_height: -1, max_height: -1, alignment: Alignment2D::CENTER };
/// ```
///
/// and only XPUI can make what it stands for:
///
/// ```compile_fail,E0603
/// use xpui::prelude::*;
/// use xpui::{Alignment2D, Rest};
///
/// let square = Frame { width: 44, height: 44, min_width: -1, max_width: -1, min_height: -1, max_height: -1, alignment: Alignment2D::CENTER, rest: Rest(()) };
/// ```
pub const NATURAL: Frame = Frame {
    width: UNSET,
    height: UNSET,
    min_width: UNSET,
    max_width: UNSET,
    min_height: UNSET,
    max_height: UNSET,
    alignment: Alignment2D::CENTER,
    rest: Rest(()),
};

/// A frame that fixes sizes only: what `NATURAL.width(..)`, `.height(..)`
/// and `.alignment(..)` make. Its layout is the smallest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedFrame(Frame);

/// A frame with a least or a most size: what any `min_*` or `max_*` method
/// makes. It lays out by SwiftUI's whole rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundedFrame(Frame);

/// The builder methods, one per field, on each of the three types: those
/// fixing a size or placing the child keep a frame fixed, a least or a most
/// makes it bounded.
macro_rules! builder {
    ($ty:ty, $value:ident => $frame:expr, $fixed:ident) => {
        impl $ty {
            /// Exactly `width` wide.
            pub const fn width(self, width: i32) -> $fixed {
                let $value = self;
                $fixed(Frame { width, ..$frame })
            }
            /// Exactly `height` tall.
            pub const fn height(self, height: i32) -> $fixed {
                let $value = self;
                $fixed(Frame { height, ..$frame })
            }
            /// The child placed by `alignment` in a frame of another size.
            pub const fn alignment(self, alignment: Alignment2D) -> $fixed {
                let $value = self;
                $fixed(Frame {
                    alignment,
                    ..$frame
                })
            }
            /// At least `min_width` wide.
            pub const fn min_width(self, min_width: i32) -> BoundedFrame {
                let $value = self;
                BoundedFrame(Frame {
                    min_width,
                    ..$frame
                })
            }
            /// At most `max_width` wide; [`INFINITY`] takes all the width offered.
            pub const fn max_width(self, max_width: i32) -> BoundedFrame {
                let $value = self;
                BoundedFrame(Frame {
                    max_width,
                    ..$frame
                })
            }
            /// At least `min_height` tall.
            pub const fn min_height(self, min_height: i32) -> BoundedFrame {
                let $value = self;
                BoundedFrame(Frame {
                    min_height,
                    ..$frame
                })
            }
            /// At most `max_height` tall; [`INFINITY`] takes all the height
            /// offered.
            pub const fn max_height(self, max_height: i32) -> BoundedFrame {
                let $value = self;
                BoundedFrame(Frame {
                    max_height,
                    ..$frame
                })
            }
        }
    };
}

builder!(Frame, frame => frame, FixedFrame);
builder!(FixedFrame, fixed => fixed.0, FixedFrame);
builder!(BoundedFrame, bounded => bounded.0, BoundedFrame);

impl FixedFrame {
    /// A frame that sets no size: it hides its child's flexibility.
    pub(crate) const NATURAL: FixedFrame = FixedFrame(NATURAL);
}

pub(crate) mod sealed {
    use super::Kind;

    /// What `.frame(..)` takes: a [`Frame`](crate::Frame), a chain from
    /// [`NATURAL`](crate::NATURAL), or [`frame!`](crate::frame!).
    #[diagnostic::on_unimplemented(
        message = "`{Self}` is not a frame: write `Frame {{ width: .., ..NATURAL }}`, `NATURAL.width(..)` or `frame!(width: ..)`",
        label = "not a frame"
    )]
    pub trait FrameSpec: Copy {
        /// The layout the frame needs: the methods and the macro carry it in
        /// their type; a written-out frame picks it when it is built.
        #[doc(hidden)]
        type Kind: Kind;
        /// The sizes.
        #[doc(hidden)]
        fn frame(self) -> super::Frame;
    }
}

impl sealed::FrameSpec for FixedFrame {
    type Kind = Fixed;
    #[inline(always)]
    fn frame(self) -> Frame {
        self.0
    }
}

impl sealed::FrameSpec for BoundedFrame {
    type Kind = Bounded;
    #[inline(always)]
    fn frame(self) -> Frame {
        self.0
    }
}

impl sealed::FrameSpec for Frame {
    type Kind = Literal;
    #[inline(always)]
    fn frame(self) -> Frame {
        self
    }
}

impl<V> Framed<V, Fixed> {
    /// `child` in a fixed frame: XPUI's own frames.
    #[inline(always)]
    pub(crate) fn fixed(child: V, frame: FixedFrame) -> Self {
        Framed::new(child, frame)
    }
}

/// A [`Frame`] in labels, the rest unset: `frame!(width: 44, max_height:
/// INFINITY)` is `NATURAL.width(44).max_height(INFINITY)`. A label is a
/// field's name.
///
/// A label or a field that is not one of the frame's is refused with the
/// name it is closest to:
///
/// ```compile_fail,E0599
/// use xpui::prelude::*;
///
/// # xpui::testing::install();
/// Modifiers::<()>::frame(Text::new("OK"), frame!(widht: 44));
/// ```
///
/// ```compile_fail,E0560
/// use xpui::prelude::*;
///
/// let square = Frame { widht: 44, ..NATURAL };
/// ```
#[macro_export]
macro_rules! frame {
    ($($label:ident : $value:expr),+ $(,)?) => {
        $crate::NATURAL $(.$label($value))+
    };
}
