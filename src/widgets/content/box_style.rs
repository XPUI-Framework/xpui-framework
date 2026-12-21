//! How a box is outlined: its corners and its stroke.

use crate::host::Ink;

/// How a [`GroupBox`](crate::GroupBox) or a [`StatTile`](crate::StatTile)
/// is outlined: the radius of its corners, and its stroke's width and ink.
///
/// Start from [`themed`](BoxStyle::themed), the default, and change what
/// differs: a part left unset keeps the theme's, so `themed().radius(8)`
/// changes the corners alone. A box's outline is what draws it, so it is
/// always at least 1 pixel wide.
///
/// ```rust
/// # use xpui::{BoxStyle, GroupBox, Ink, StatTile, Text};
/// # xpui::testing::install();
/// // The theme's outline, its corners rounded to 8 pixels.
/// const SECTION: BoxStyle = BoxStyle::themed().radius(8);
/// # let _: GroupBox<()> =
/// GroupBox::new("This week", Text::new("12 h")).box_style(SECTION)
/// # ;
/// StatTile::new("Pages", "1,204").box_style(SECTION.stroke(2, Ink::Black));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BoxStyle {
    /// The corners' radius, plus 1; 0 is the theme's, half the room a box
    /// leaves inside its outline.
    radius: u16,
    /// The outline's width, less 1.
    width: u8,
    /// The outline's ink.
    ink: Ink,
}

impl BoxStyle {
    /// The theme's box, the default: its corners rounded to half the room it
    /// leaves inside, outlined 1 pixel wide in [`Ink::Black`].
    pub const fn themed() -> Self {
        // All zeros: a box carrying the theme's style is one word, and one
        // that is never given another costs next to nothing.
        BoxStyle {
            radius: 0,
            width: 0,
            ink: Ink::Black,
        }
    }

    /// The corners rounded to `radius` pixels; 0 or less, square.
    pub const fn radius(mut self, radius: i32) -> Self {
        // Not `clamp`, whose check links a panic.
        self.radius = if radius <= 0 {
            1
        } else if radius >= u16::MAX as i32 {
            u16::MAX
        } else {
            radius as u16 + 1
        };
        self
    }

    /// An outline `width` pixels wide, 1 at least, in `ink`, inside the
    /// box's edge.
    pub const fn stroke(mut self, width: i32, ink: Ink) -> Self {
        self.width = if width <= 1 {
            0
        } else if width > u8::MAX as i32 {
            u8::MAX
        } else {
            (width - 1) as u8
        };
        self.ink = ink;
        self
    }

    /// The corners' radius in a box leaving `pad` inside its outline.
    pub(crate) const fn corner(&self, pad: i32) -> i32 {
        match self.radius {
            0 => pad / 2,
            radius => radius as i32 - 1,
        }
    }

    /// The outline's width and ink.
    pub(crate) const fn outline(&self) -> (i32, Ink) {
        (self.width as i32 + 1, self.ink)
    }
}

impl Default for BoxStyle {
    fn default() -> Self {
        BoxStyle::themed()
    }
}

#[cfg(test)]
mod tests;
