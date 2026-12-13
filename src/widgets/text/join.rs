//! Short strings built without `core::fmt`.
//!
//! `format!` links the whole formatting machinery, kilobytes of every image
//! that uses it. A label only ever puts words and whole numbers side by side,
//! so [`join!`](crate::join) does that and nothing more.

use alloc::string::String;

/// One part of a [`join!`](crate::join): words, or a number in decimal.
pub trait Piece {
    /// Appends this part to `out`.
    fn push_to(&self, out: &mut String);
}

impl<T: Piece + ?Sized> Piece for &T {
    fn push_to(&self, out: &mut String) {
        (**self).push_to(out);
    }
}

impl Piece for str {
    fn push_to(&self, out: &mut String) {
        out.push_str(self);
    }
}

impl Piece for String {
    fn push_to(&self, out: &mut String) {
        out.push_str(self);
    }
}

impl Piece for char {
    fn push_to(&self, out: &mut String) {
        out.push(*self);
    }
}

impl Piece for u32 {
    fn push_to(&self, out: &mut String) {
        Padded(*self, 1).push_to(out);
    }
}

impl Piece for usize {
    fn push_to(&self, out: &mut String) {
        // Past `u32` the number is out of any range a screen shows: the
        // largest one stands in for it rather than a wrapped one.
        Padded(u32::try_from(*self).unwrap_or(u32::MAX), 1).push_to(out);
    }
}

impl Piece for u8 {
    fn push_to(&self, out: &mut String) {
        Padded(u32::from(*self), 1).push_to(out);
    }
}

impl Piece for i32 {
    fn push_to(&self, out: &mut String) {
        if *self < 0 {
            out.push('-');
        }
        self.unsigned_abs().push_to(out);
    }
}

/// A number with zeros in front to make at least `.1` digits: `Padded(5, 2)`
/// is "05".
pub struct Padded(pub u32, pub usize);

impl Piece for Padded {
    fn push_to(&self, out: &mut String) {
        let Padded(value, width) = *self;
        // The place of the first digit, and how many there are: written from
        // the first, so no digit waits in a buffer on the stack, under a
        // screen's body, where the stack is deepest.
        let (mut place, mut count) = (1, 1);
        while value / place >= 10 {
            place *= 10;
            count += 1;
        }
        // Short of `width`, zeros in front, however wide.
        for _ in count..width {
            out.push('0');
        }
        loop {
            out.push(char::from(b'0' + (value / place % 10) as u8));
            if place == 1 {
                break;
            }
            place /= 10;
        }
    }
}

/// An empty string, for [`join!`](crate::join) to append to.
#[doc(hidden)]
pub fn __start() -> String {
    String::new()
}

/// The given parts, one after another, as a `String`: words (`&str`,
/// `String`, `char`) and numbers (`u8`, `u32`, `usize`, `i32`, [`Padded`]).
///
/// ```rust
/// # use xpui::{Padded, join};
/// let (level, moves, hour, minute) = (3u32, 12u32, 9u32, 5u32);
/// assert_eq!(join!("Level ", level, "   Moves ", moves), "Level 3   Moves 12");
/// assert_eq!(join!(hour, ":", Padded(minute, 2)), "9:05");
/// ```
#[macro_export]
macro_rules! join {
    ($($piece:expr),+ $(,)?) => {{
        let mut out = $crate::__join_start();
        $( $crate::Piece::push_to(&$piece, &mut out); )+
        out
    }};
}

#[cfg(test)]
mod tests {
    use super::Padded;

    #[test]
    fn words_and_numbers_side_by_side() {
        assert_eq!(join!("Level ", 3u32, " of ", 10usize), "Level 3 of 10");
        assert_eq!(join!(-42, 'x', 0u32), "-42x0");
        assert_eq!(join!(i32::MIN), "-2147483648");
        assert_eq!(join!(u32::MAX), "4294967295");
    }

    #[test]
    fn every_digit_of_a_power_of_ten_is_written() {
        assert_eq!(
            join!(9u32, " ", 10u32, " ", 99u32, " ", 100u32),
            "9 10 99 100"
        );
        assert_eq!(join!(1_000_000_000u32), "1000000000");
        assert_eq!(join!(Padded(100, 5)), "00100");
    }

    #[test]
    fn padding_adds_zeros_and_never_cuts() {
        assert_eq!(join!(Padded(5, 2)), "05");
        assert_eq!(join!(Padded(0, 3)), "000");
        assert_eq!(join!(Padded(7, 12)), "000000000007", "past ten digits");
        assert_eq!(join!(Padded(u32::MAX, 1)), "4294967295");
        assert_eq!(join!(Padded(1234, 2)), "1234");
    }
}
