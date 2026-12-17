// SPDX-License-Identifier: Apache-2.0
//
// Written in 2022-2026 by Dr. Maxim Orlovsky <orlovsky@ubideco.org>
//
// Copyright 2022-2026 Laboratories for Ubiquitous and Deterministic Computing,
// Institute for Distributed and Cognitive Computing (InDCS), Switzerland.
// All rights reserved.
//
// Copyright (C) 2022-2026 Dr Maxim Orlovsky.
// All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not
// use this file except in compliance with the License. You may obtain a copy of
// the License at <http://www.apache.org/licenses/LICENSE-2.0>
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the
// License for the specific language governing permissions and limitations under
// the License.

//! Restricted ASCII character sets for `RString` and byte-level validation.

use core::fmt::{self, Debug, Display, Formatter};
#[cfg(feature = "ascii")]
use core::ops::{Deref, DerefMut};

#[cfg(feature = "ascii")]
use ascii::AsciiChar;

/// Error returned when a byte or character is outside of a restricted character
/// set.
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct CharsetError(
    /// The rejected byte value.
    pub u8,
);

impl Display for CharsetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "byte {:#04x} is outside of the restricted character set",
            self.0
        )
    }
}

impl core::error::Error for CharsetError {}

/// Trait for character sets restricting allowed ASCII bytes in `RString`.
///
/// Every valid value of an implementing type must convert into an ASCII byte
/// (`0x00..=0x7F`) via `Into<u8>`, and [`Display`] must format that single
/// character.
pub trait RestrictedCharSet: Copy + Default + Into<u8> + TryFrom<u8> + Display {
    /// Returns whether `byte` belongs to this character set.
    #[inline]
    fn contains(byte: u8) -> bool {
        Self::try_from(byte).is_ok()
    }
}

/// Wrapper around [`AsciiChar`] representing the full 7-bit ASCII character set
/// (`0x00..=0x7F`) as a [`RestrictedCharSet`].
#[cfg(feature = "ascii")]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AsciiSym(AsciiChar);

#[cfg(feature = "ascii")]
impl AsciiSym {
    /// Uppercase Latin `'A'` character constant (also used as [`Default`]).
    pub const A: Self = Self(AsciiChar::A);

    /// Wraps an [`AsciiChar`] into [`AsciiSym`].
    #[inline]
    pub const fn from_ascii_char(ch: AsciiChar) -> Self {
        Self(ch)
    }

    /// Returns the wrapped [`AsciiChar`].
    #[inline]
    pub const fn as_ascii_char(self) -> AsciiChar {
        self.0
    }

    /// Unwraps the inner [`AsciiChar`].
    #[inline]
    pub const fn into_ascii_char(self) -> AsciiChar {
        self.0
    }

    /// Returns the 7-bit ASCII byte value.
    #[inline]
    pub fn as_byte(self) -> u8 {
        self.0.as_byte()
    }

    /// Returns the character as [`char`].
    #[inline]
    pub fn as_char(self) -> char {
        self.0.as_char()
    }

    /// Converts a byte into [`AsciiSym`] if it is in `0x00..=0x7F`.
    #[inline]
    pub fn from_byte(value: u8) -> Option<Self> {
        AsciiChar::from_ascii(value).ok().map(Self)
    }

    /// Returns whether `byte` is a valid 7-bit ASCII character (`0x00..=0x7F`).
    #[inline]
    pub const fn contains(byte: u8) -> bool {
        byte <= 0x7F
    }
}

#[cfg(feature = "ascii")]
impl Default for AsciiSym {
    #[inline]
    fn default() -> Self {
        Self::A
    }
}

#[cfg(feature = "ascii")]
impl Deref for AsciiSym {
    type Target = AsciiChar;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "ascii")]
impl DerefMut for AsciiSym {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(feature = "ascii")]
impl Debug for AsciiSym {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.0, f)
    }
}

#[cfg(feature = "ascii")]
impl Display for AsciiSym {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiChar> for AsciiSym {
    #[inline]
    fn from(ch: AsciiChar) -> Self {
        Self(ch)
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiSym> for AsciiChar {
    #[inline]
    fn from(value: AsciiSym) -> Self {
        value.0
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiSym> for u8 {
    #[inline]
    fn from(value: AsciiSym) -> Self {
        value.0.as_byte()
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiSym> for char {
    #[inline]
    fn from(value: AsciiSym) -> Self {
        value.0.as_char()
    }
}

#[cfg(feature = "ascii")]
impl TryFrom<u8> for AsciiSym {
    type Error = CharsetError;

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_byte(value).ok_or(CharsetError(value))
    }
}

#[cfg(feature = "ascii")]
impl RestrictedCharSet for AsciiSym {}

/// Printable ASCII character in the range `' '..='~'` (`0x20..=0x7E`),
/// excluding control characters (`0x00..=0x1F` and `0x7F`).
#[cfg(feature = "ascii")]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct AsciiPrintable(AsciiChar);

#[cfg(feature = "ascii")]
impl AsciiPrintable {
    /// Uppercase Latin `'A'` character constant (also used as [`Default`]).
    pub const A: Self = Self(AsciiChar::A);

    /// Returns the wrapped [`AsciiChar`].
    #[inline]
    pub const fn as_ascii_char(self) -> AsciiChar {
        self.0
    }

    /// Unwraps the inner [`AsciiChar`].
    #[inline]
    pub const fn into_ascii_char(self) -> AsciiChar {
        self.0
    }

    /// Returns the ASCII byte value in `0x20..=0x7E`.
    #[inline]
    pub fn as_byte(self) -> u8 {
        self.0.as_byte()
    }

    /// Returns the character as [`char`].
    #[inline]
    pub fn as_char(self) -> char {
        self.0.as_char()
    }

    /// Converts a byte into [`AsciiPrintable`] if it is in `b' '..=b'~'`.
    #[inline]
    pub fn from_byte(value: u8) -> Option<Self> {
        if !matches!(value, b' '..=b'~') {
            return None;
        }
        AsciiChar::from_ascii(value).ok().map(Self)
    }

    /// Returns whether `byte` is a printable ASCII character (`0x20..=0x7E`).
    #[inline]
    pub const fn contains(byte: u8) -> bool {
        matches!(byte, b' '..=b'~')
    }
}

#[cfg(feature = "ascii")]
impl Default for AsciiPrintable {
    #[inline]
    fn default() -> Self {
        Self::A
    }
}

#[cfg(feature = "ascii")]
impl Deref for AsciiPrintable {
    type Target = AsciiChar;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "ascii")]
impl Display for AsciiPrintable {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiPrintable> for AsciiChar {
    #[inline]
    fn from(value: AsciiPrintable) -> Self {
        value.0
    }
}

#[cfg(feature = "ascii")]
impl TryFrom<AsciiChar> for AsciiPrintable {
    type Error = CharsetError;

    #[inline]
    fn try_from(value: AsciiChar) -> Result<Self, Self::Error> {
        Self::try_from(value.as_byte())
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiPrintable> for u8 {
    #[inline]
    fn from(value: AsciiPrintable) -> Self {
        value.0.as_byte()
    }
}

#[cfg(feature = "ascii")]
impl From<AsciiPrintable> for char {
    #[inline]
    fn from(value: AsciiPrintable) -> Self {
        value.0.as_char()
    }
}

#[cfg(feature = "ascii")]
impl TryFrom<u8> for AsciiPrintable {
    type Error = CharsetError;

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_byte(value).ok_or(CharsetError(value))
    }
}

#[cfg(feature = "ascii")]
impl RestrictedCharSet for AsciiPrintable {}

macro_rules! charset_enum {
    ($doc:literal, $name:ident, default = $default:ident; $($group:ident),+ $(,)?) => {
        charset_enum!(@acc $doc, $name, $default, [ $($group),+ ] -> [] []);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, []
        -> [ $($variants:tt)* ] [ $($var_names:ident),+ ]
    ) => {
        #[doc = $doc]
        #[allow(non_camel_case_types)]
        #[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
        #[repr(u8)]
        pub enum $name {
            $($variants)*
        }

        impl $name {
            /// Returns the ASCII byte value of this character.
            #[inline]
            pub const fn as_byte(self) -> u8 {
                self as u8
            }

            /// Returns this character as [`char`].
            #[inline]
            pub const fn as_char(self) -> char {
                self as u8 as char
            }

            /// Converts a byte into this character set if allowed.
            #[inline]
            pub const fn from_byte(value: u8) -> Option<Self> {
                match value {
                    $( x if x == Self::$var_names as u8 => Some(Self::$var_names), )+
                    _ => None,
                }
            }

            /// Returns whether `byte` belongs to this character set.
            #[inline]
            pub const fn contains(byte: u8) -> bool {
                Self::from_byte(byte).is_some()
            }

            /// Returns this character as [`AsciiChar`].
            #[cfg(feature = "ascii")]
            #[inline]
            pub fn as_ascii_char(self) -> AsciiChar {
                AsciiChar::from_ascii(self as u8).expect("charset byte is valid ASCII")
            }
        }

        impl Default for $name {
            #[inline]
            fn default() -> Self {
                Self::$default
            }
        }

        impl Display for $name {
            #[inline]
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                fmt::Write::write_char(f, self.as_char())
            }
        }

        impl From<$name> for u8 {
            #[inline]
            fn from(value: $name) -> Self {
                value as u8
            }
        }

        impl From<$name> for char {
            #[inline]
            fn from(value: $name) -> Self {
                value as u8 as char
            }
        }

        impl TryFrom<u8> for $name {
            type Error = CharsetError;

            #[inline]
            fn try_from(value: u8) -> Result<Self, Self::Error> {
                Self::from_byte(value).ok_or(CharsetError(value))
            }
        }

        #[cfg(feature = "ascii")]
        impl From<$name> for AsciiChar {
            #[inline]
            fn from(value: $name) -> Self {
                value.as_ascii_char()
            }
        }

        #[cfg(feature = "ascii")]
        impl TryFrom<AsciiChar> for $name {
            type Error = CharsetError;

            #[inline]
            fn try_from(value: AsciiChar) -> Result<Self, Self::Error> {
                Self::try_from(value.as_byte())
            }
        }

        impl RestrictedCharSet for $name {}
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ dot $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Period character `'.'`.
            Dot = b'.',
        ] [ $($names,)* Dot ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ dash $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Hyphen-minus character `'-'`.
            Dash = b'-',
        ] [ $($names,)* Dash ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ lodash $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Underscore character `'_'`.
            Lodash = b'_',
        ] [ $($names,)* Lodash ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ digits $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Digit `'0'`.
            Zero = b'0',
            /// Digit `'1'`.
            One = b'1',
            /// Digit `'2'`.
            Two = b'2',
            /// Digit `'3'`.
            Three = b'3',
            /// Digit `'4'`.
            Four = b'4',
            /// Digit `'5'`.
            Five = b'5',
            /// Digit `'6'`.
            Six = b'6',
            /// Digit `'7'`.
            Seven = b'7',
            /// Digit `'8'`.
            Eight = b'8',
            /// Digit `'9'`.
            Nine = b'9',
        ] [ $($names,)* Zero, One, Two, Three, Four, Five, Six, Seven, Eight, Nine ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ hex_caps $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Hexadecimal digit `'A'`.
            Ten = b'A',
            /// Hexadecimal digit `'B'`.
            Eleven = b'B',
            /// Hexadecimal digit `'C'`.
            Twelve = b'C',
            /// Hexadecimal digit `'D'`.
            Thirteen = b'D',
            /// Hexadecimal digit `'E'`.
            Fourteen = b'E',
            /// Hexadecimal digit `'F'`.
            Fifteen = b'F',
        ] [ $($names,)* Ten, Eleven, Twelve, Thirteen, Fourteen, Fifteen ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ hex_small $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Hexadecimal digit `'a'`.
            Ten = b'a',
            /// Hexadecimal digit `'b'`.
            Eleven = b'b',
            /// Hexadecimal digit `'c'`.
            Twelve = b'c',
            /// Hexadecimal digit `'d'`.
            Thirteen = b'd',
            /// Hexadecimal digit `'e'`.
            Fourteen = b'e',
            /// Hexadecimal digit `'f'`.
            Fifteen = b'f',
        ] [ $($names,)* Ten, Eleven, Twelve, Thirteen, Fourteen, Fifteen ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ caps $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Uppercase letter `'A'`.
            A = b'A',
            /// Uppercase letter `'B'`.
            B = b'B',
            /// Uppercase letter `'C'`.
            C = b'C',
            /// Uppercase letter `'D'`.
            D = b'D',
            /// Uppercase letter `'E'`.
            E = b'E',
            /// Uppercase letter `'F'`.
            F = b'F',
            /// Uppercase letter `'G'`.
            G = b'G',
            /// Uppercase letter `'H'`.
            H = b'H',
            /// Uppercase letter `'I'`.
            I = b'I',
            /// Uppercase letter `'J'`.
            J = b'J',
            /// Uppercase letter `'K'`.
            K = b'K',
            /// Uppercase letter `'L'`.
            L = b'L',
            /// Uppercase letter `'M'`.
            M = b'M',
            /// Uppercase letter `'N'`.
            N = b'N',
            /// Uppercase letter `'O'`.
            O = b'O',
            /// Uppercase letter `'P'`.
            P = b'P',
            /// Uppercase letter `'Q'`.
            Q = b'Q',
            /// Uppercase letter `'R'`.
            R = b'R',
            /// Uppercase letter `'S'`.
            S = b'S',
            /// Uppercase letter `'T'`.
            T = b'T',
            /// Uppercase letter `'U'`.
            U = b'U',
            /// Uppercase letter `'V'`.
            V = b'V',
            /// Uppercase letter `'W'`.
            W = b'W',
            /// Uppercase letter `'X'`.
            X = b'X',
            /// Uppercase letter `'Y'`.
            Y = b'Y',
            /// Uppercase letter `'Z'`.
            Z = b'Z',
        ] [
            $($names,)*
            A, B, C, D, E, F, G, H, I, J, K, L, M,
            N, O, P, Q, R, S, T, U, V, W, X, Y, Z
        ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ small_upper $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Lowercase letter `'a'`.
            A = b'a',
            /// Lowercase letter `'b'`.
            B = b'b',
            /// Lowercase letter `'c'`.
            C = b'c',
            /// Lowercase letter `'d'`.
            D = b'd',
            /// Lowercase letter `'e'`.
            E = b'e',
            /// Lowercase letter `'f'`.
            F = b'f',
            /// Lowercase letter `'g'`.
            G = b'g',
            /// Lowercase letter `'h'`.
            H = b'h',
            /// Lowercase letter `'i'`.
            I = b'i',
            /// Lowercase letter `'j'`.
            J = b'j',
            /// Lowercase letter `'k'`.
            K = b'k',
            /// Lowercase letter `'l'`.
            L = b'l',
            /// Lowercase letter `'m'`.
            M = b'm',
            /// Lowercase letter `'n'`.
            N = b'n',
            /// Lowercase letter `'o'`.
            O = b'o',
            /// Lowercase letter `'p'`.
            P = b'p',
            /// Lowercase letter `'q'`.
            Q = b'q',
            /// Lowercase letter `'r'`.
            R = b'r',
            /// Lowercase letter `'s'`.
            S = b's',
            /// Lowercase letter `'t'`.
            T = b't',
            /// Lowercase letter `'u'`.
            U = b'u',
            /// Lowercase letter `'v'`.
            V = b'v',
            /// Lowercase letter `'w'`.
            W = b'w',
            /// Lowercase letter `'x'`.
            X = b'x',
            /// Lowercase letter `'y'`.
            Y = b'y',
            /// Lowercase letter `'z'`.
            Z = b'z',
        ] [
            $($names,)*
            A, B, C, D, E, F, G, H, I, J, K, L, M,
            N, O, P, Q, R, S, T, U, V, W, X, Y, Z
        ]);
    };
    (
        @acc $doc:literal, $name:ident, $default:ident, [ small $(, $rest:ident)* ]
        -> [ $($acc:tt)* ] [ $($names:ident),* ]
    ) => {
        charset_enum!(@acc $doc, $name, $default, [ $($rest),* ] -> [
            $($acc)*
            /// Lowercase letter `'a'`.
            a = b'a',
            /// Lowercase letter `'b'`.
            b = b'b',
            /// Lowercase letter `'c'`.
            c = b'c',
            /// Lowercase letter `'d'`.
            d = b'd',
            /// Lowercase letter `'e'`.
            e = b'e',
            /// Lowercase letter `'f'`.
            f = b'f',
            /// Lowercase letter `'g'`.
            g = b'g',
            /// Lowercase letter `'h'`.
            h = b'h',
            /// Lowercase letter `'i'`.
            i = b'i',
            /// Lowercase letter `'j'`.
            j = b'j',
            /// Lowercase letter `'k'`.
            k = b'k',
            /// Lowercase letter `'l'`.
            l = b'l',
            /// Lowercase letter `'m'`.
            m = b'm',
            /// Lowercase letter `'n'`.
            n = b'n',
            /// Lowercase letter `'o'`.
            o = b'o',
            /// Lowercase letter `'p'`.
            p = b'p',
            /// Lowercase letter `'q'`.
            q = b'q',
            /// Lowercase letter `'r'`.
            r = b'r',
            /// Lowercase letter `'s'`.
            s = b's',
            /// Lowercase letter `'t'`.
            t = b't',
            /// Lowercase letter `'u'`.
            u = b'u',
            /// Lowercase letter `'v'`.
            v = b'v',
            /// Lowercase letter `'w'`.
            w = b'w',
            /// Lowercase letter `'x'`.
            x = b'x',
            /// Lowercase letter `'y'`.
            y = b'y',
            /// Lowercase letter `'z'`.
            z = b'z',
        ] [
            $($names,)*
            a, b, c, d, e, f, g, h, i, j, k, l, m,
            n, o, p, q, r, s, t, u, v, w, x, y, z
        ]);
    };
}

charset_enum!("Uppercase ASCII Latin letters (`A..=Z`).", AlphaCaps, default = A; caps);
charset_enum!(
    "Uppercase ASCII Latin letters and dot (`'.'`, `A..=Z`).",
    AlphaCapsDot,
    default = Dot;
    dot, caps
);
charset_enum!(
    "Uppercase ASCII Latin letters and hyphen-minus (`'-'`, `A..=Z`).",
    AlphaCapsDash,
    default = Dash;
    dash, caps
);
charset_enum!(
    "Uppercase ASCII Latin letters and underscore (`A..=Z`, `'_'`).",
    AlphaCapsLodash,
    default = Lodash;
    caps, lodash
);

charset_enum!("Lowercase ASCII Latin letters (`a..=z`).", AlphaSmall, default = A; small_upper);
charset_enum!(
    "Lowercase ASCII Latin letters and dot (`'.'`, `a..=z`).",
    AlphaSmallDot,
    default = Dot;
    dot, small_upper
);
charset_enum!(
    "Lowercase ASCII Latin letters and hyphen-minus (`'-'`, `a..=z`).",
    AlphaSmallDash,
    default = Dash;
    dash, small_upper
);
charset_enum!(
    "Lowercase ASCII Latin letters and underscore (`'_'`, `a..=z`).",
    AlphaSmallLodash,
    default = Lodash;
    lodash, small_upper
);

charset_enum!("ASCII Latin letters (`A..=Z`, `a..=z`).", Alpha, default = A; caps, small);
charset_enum!(
    "ASCII Latin letters and dot (`'.'`, `A..=Z`, `a..=z`).",
    AlphaDot,
    default = Dot;
    dot, caps, small
);
charset_enum!(
    "ASCII Latin letters and hyphen-minus (`'-'`, `A..=Z`, `a..=z`).",
    AlphaDash,
    default = Dash;
    dash, caps, small
);
charset_enum!(
    "ASCII Latin letters and underscore (`A..=Z`, `'_'`, `a..=z`).",
    AlphaLodash,
    default = Lodash;
    caps, lodash, small
);

charset_enum!("Decimal ASCII digits (`0..=9`).", Dec, default = Zero; digits);
charset_enum!("Decimal ASCII digits and dot (`'.'`, `0..=9`).", DecDot, default = Dot; dot, digits);
charset_enum!(
    "Uppercase hexadecimal ASCII digits (`0..=9`, `A..=F`).",
    HexDecCaps,
    default = Zero;
    digits, hex_caps
);
charset_enum!(
    "Lowercase hexadecimal ASCII digits (`0..=9`, `a..=f`).",
    HexDecSmall,
    default = Zero;
    digits, hex_small
);

charset_enum!(
    "Decimal digits and uppercase ASCII Latin letters (`0..=9`, `A..=Z`).",
    AlphaCapsNum,
    default = A;
    digits, caps
);
charset_enum!(
    "Alphanumeric ASCII characters (`0..=9`, `A..=Z`, `a..=z`).",
    AlphaNum,
    default = A;
    digits, caps, small
);
charset_enum!(
    "Alphanumeric ASCII characters and dot (`'.'`, `0..=9`, `A..=Z`, `a..=z`).",
    AlphaNumDot,
    default = Dot;
    dot, digits, caps, small
);
charset_enum!(
    "Alphanumeric ASCII characters and hyphen-minus (`'-'`, `0..=9`, `A..=Z`, `a..=z`).",
    AlphaNumDash,
    default = Dash;
    dash, digits, caps, small
);
charset_enum!(
    "Alphanumeric ASCII characters and underscore (`0..=9`, `A..=Z`, `'_'`, `a..=z`).",
    AlphaNumLodash,
    default = Lodash;
    digits, caps, lodash, small
);

#[cfg(test)]
mod tests {
    use core::fmt::Write;

    use super::*;

    #[test]
    fn charset_error_display_and_traits() {
        struct Buf([u8; 64], usize);
        impl Write for Buf {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                let end = self.1 + s.len();
                self.0[self.1..end].copy_from_slice(s.as_bytes());
                self.1 = end;
                Ok(())
            }
        }
        let err = CharsetError(0xFF);
        let copy = err;
        assert_eq!(err, copy);
        assert!(core::error::Error::source(&err).is_none());
        let mut buf = Buf([0; 64], 0);
        write!(buf, "{err}").unwrap();
        assert_eq!(
            core::str::from_utf8(&buf.0[..buf.1]).unwrap(),
            "byte 0xff is outside of the restricted character set"
        );
    }

    #[test]
    fn core_charsets_roundtrip_and_reject_invalid() {
        assert_eq!(AlphaCaps::default(), AlphaCaps::A);
        assert_eq!(AlphaCapsLodash::default(), AlphaCapsLodash::Lodash);
        assert_eq!(AlphaNumLodash::default(), AlphaNumLodash::Lodash);
        assert_eq!(Dec::default(), Dec::Zero);
        assert_eq!(HexDecCaps::try_from(b'F'), Ok(HexDecCaps::Fifteen));
        assert_eq!(HexDecCaps::try_from(b'f'), Err(CharsetError(b'f')));
        assert_eq!(HexDecSmall::try_from(b'f'), Ok(HexDecSmall::Fifteen));
        assert_eq!(HexDecSmall::try_from(b'F'), Err(CharsetError(b'F')));
        assert!(AlphaNumLodash::contains(b'_'));
        assert!(AlphaNumLodash::contains(b'9'));
        assert!(!AlphaNumLodash::contains(b'-'));
        assert!(<AlphaDash as RestrictedCharSet>::contains(b'-'));
        assert!(!<AlphaDash as RestrictedCharSet>::contains(b'_'));
    }
}
