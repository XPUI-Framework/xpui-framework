//! Bitmaps.

use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::geometry::{Point, Size};
use crate::host::{IconRef, Renderer};
use crate::view::{Element, Node};

/// A 1-bit bitmap.
///
/// # Buffer format
///
/// Row-major, top row first, MSB first within each byte, `(width + 7) / 8`
/// bytes per row with each row padded independently — and **bit 0 is ink,
/// bit 1 is white**. That polarity is inverted from the usual convention, so a
/// buffer produced elsewhere will very likely render as a negative.
///
/// An asset in flash is borrowed, not copied: copying one onto a small heap
/// to draw it is waste. An image made at run time, such as a book's cover,
/// is [`owned`](Image::owned): it takes the buffer without copying it, and
/// a clone shares it, so the screen keeps the image in its state and a body
/// rebuilt every frame clones a pointer, not the pixels.
///
/// ```rust
/// # use xpui::Image;
/// # xpui::testing::install();
/// # static LOGO_120: [u8; 15 * 120] = [0; 15 * 120];
/// # let pixels = vec![0xff; 12 * 144];
/// Image::new(&LOGO_120, 120, 120);
/// let cover = Image::owned(pixels, 96, 144);
/// let shown = cover.clone(); // the same pixels
/// ```
#[derive(Clone)]
pub struct Image {
    data: Pixels,
    source: Size,
    measured: Size,
}

impl Image {
    /// Wraps a bitmap of `width` x `height` pixels.
    ///
    /// Renders nothing if the buffer is too short for those dimensions, rather
    /// than reading past the end of it.
    pub fn new(data: &'static [u8], width: i32, height: i32) -> Self {
        Image {
            data: Pixels::Borrowed(data),
            source: Size::new(width, height),
            measured: Size::ZERO,
        }
    }

    /// Wraps a bitmap made at run time, of `width` x `height` pixels, in the
    /// same format as [`new`](Image::new).
    ///
    /// Renders nothing if the buffer is too short for those dimensions.
    pub fn owned(data: Vec<u8>, width: i32, height: i32) -> Self {
        Image {
            data: Pixels::Shared(Rc::new(data)),
            source: Size::new(width, height),
            measured: Size::ZERO,
        }
    }

    /// Whether the buffer is long enough for the stated dimensions.
    pub(crate) fn is_valid(&self) -> bool {
        holds(self.data.bytes(), self.source)
    }
}

/// Whether `data` holds a bitmap of `size`: something to draw, and a byte for
/// every eight pixels of every row. A size whose bytes would not fit in a
/// `usize`, as on a 32-bit device, is more than any buffer holds.
pub(crate) fn holds(data: &[u8], size: Size) -> bool {
    let row_bytes = (size.width.max(0) as usize).div_ceil(8);
    let needed = row_bytes.checked_mul(size.height.max(0) as usize);
    !size.is_empty() && needed.is_some_and(|needed| data.len() >= needed)
}

/// Where an [`Image`]'s pixels live.
#[derive(Clone)]
enum Pixels {
    /// In flash, for the life of the program.
    Borrowed(&'static [u8]),
    /// On the heap, shared by every clone. A `Vec` behind the `Rc` rather
    /// than an `Rc<[u8]>`, which would copy the buffer to make.
    Shared(Rc<Vec<u8>>),
}

impl Pixels {
    fn bytes(&self) -> &[u8] {
        match self {
            Pixels::Borrowed(data) => data,
            Pixels::Shared(data) => data,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Image {}
impl<M> Node<M> for Image {
    fn measure(&mut self, _available: Size) {
        // A bitmap has no scaling in the renderer, so it occupies exactly its
        // own size regardless of what it is offered.
        self.measured = if self.is_valid() {
            self.source
        } else {
            Size::ZERO
        };
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        if self.measured.is_empty() {
            return;
        }
        crate::describe!(
            "image",
            crate::Rect {
                origin,
                size: self.measured
            },
            ""
        );
        Renderer::draw_image(origin, self.data.bytes(), self.source);
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Image {}
impl<M> Element<M> for Image {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

/// An icon from the host's registry.
///
/// Kept separate from [`Image`] because the two use different asset
/// conventions and are not interchangeable. Icons are drawn transparently and
/// pixel by pixel, so they follow the screen orientation; a raw bitmap does
/// not. Sizes come from the registry, so an icon always occupies its natural
/// size.
///
/// ```rust
/// # use xpui::{Icon, IconRef};
/// # /// What a backend publishes; the framework only ever sees the number.
/// # #[derive(Copy, Clone)]
/// # enum Glyph { Sun, Folder }
/// # impl From<Glyph> for IconRef {
/// #     fn from(glyph: Glyph) -> IconRef { IconRef::new(glyph as u16) }
/// # }
/// # xpui::testing::install();
/// # let light_on = true;
/// Icon::new(Glyph::Sun).filled(light_on);
/// Icon::new(Glyph::Folder).size(24);
/// ```
pub struct Icon {
    spec: IconRef,
    measured: Size,
}

impl Icon {
    /// An icon for a role, asking the host for a 32-pixel edge.
    pub fn new(icon: impl Into<IconRef>) -> Self {
        Icon {
            spec: icon.into(),
            measured: Size::ZERO,
        }
    }

    /// Solid rather than outline, where the role has both variants.
    pub fn filled(mut self, filled: bool) -> Self {
        self.spec.variant = u8::from(filled);
        self
    }

    /// Preferred edge length; the host draws the nearest size it ships.
    pub fn size(mut self, size: i32) -> Self {
        self.spec.size = size;
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Icon {}
impl<M> Node<M> for Icon {
    fn measure(&mut self, _available: Size) {
        // An unknown id reports zero and draws nothing, rather than painting
        // garbage at an arbitrary size.
        let size = Renderer::icon_size(self.spec);
        self.measured = Size::new(size, size);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        if self.measured.is_empty() {
            return;
        }
        crate::describe!("image", crate::Rect { origin, size: self.measured }, "",
            "icon" => crate::host::inspect::Num::new(i32::from(self.spec.kind)).as_str());
        Renderer::draw_icon(origin, self.spec);
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::AnElement<M> for Icon {}
impl<M> Element<M> for Icon {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use alloc::rc::Rc;
    use alloc::vec;
    use alloc::vec::Vec;

    use super::{Image, Pixels};
    use crate::geometry::{Point, Size};
    use crate::testing::{self, DrawOp};
    use crate::view::Node;

    fn drawn(mut image: Image) -> Vec<DrawOp> {
        testing::install();
        testing::reset();
        Node::<()>::measure(&mut image, Size::new(400, 400));
        Node::<()>::render(&image, Point::new(3, 4));
        testing::ops_log()
    }

    #[test]
    fn an_owned_image_draws_its_shared_pixels_without_copying_them() {
        let pixels = vec![0u8; 2 * 10];
        let at = pixels.as_ptr();
        let image = Image::owned(pixels, 12, 10);
        let Pixels::Shared(shared) = &image.data else {
            panic!("owned pixels are shared");
        };
        assert_eq!(shared.as_ptr(), at, "the buffer itself, not a copy");
        let clone = image.clone();
        assert_eq!(Rc::strong_count(shared), 2, "a clone shares it");
        drop(clone);
        let ops = drawn(image.clone());
        assert!(
            matches!(
                ops[..],
                [DrawOp::Image {
                    origin: Point { x: 3, y: 4 },
                    size: Size {
                        width: 12,
                        height: 10
                    },
                    bytes: 20
                }]
            ),
            "{ops:?}"
        );
    }

    /// Nine pixels across take two bytes a row: two rows need four. A size
    /// with no area holds nothing, whatever the buffer.
    #[test]
    fn a_buffer_holds_a_bitmap_only_with_a_byte_for_every_eight_pixels() {
        assert!(super::holds(&[0; 4], Size::new(9, 2)));
        assert!(!super::holds(&[0; 3], Size::new(9, 2)));
        assert!(!super::holds(&[0; 4], Size::new(0, 2)));
        assert!(!super::holds(&[0; 4], Size::new(9, -1)));
    }

    #[test]
    fn an_owned_image_too_short_for_its_size_draws_nothing() {
        let image = Image::owned(vec![0u8; 19], 12, 10);
        let mut measured = image.clone();
        Node::<()>::measure(&mut measured, Size::new(400, 400));
        assert_eq!(Node::<()>::size(&measured), Size::ZERO);
        assert!(drawn(image).is_empty());
    }
}
