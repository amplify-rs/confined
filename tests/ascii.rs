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

//! Checked methods of confined `AsciiString<C, Rest>`, character sets, `astr!`,
//! `*_ascii!` macros, and `ConfinedAsciiError`.

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

use confined::{
    Alpha, AlphaDash, AlphaDot, AlphaLower, AlphaLowerDash, AlphaLowerDot, AlphaLowerNum,
    AlphaLowerUnderscore, AlphaNum, AlphaNumDash, AlphaNumDot, AlphaNumUnderscore, AlphaUnderscore,
    AlphaUpper, AlphaUpperDash, AlphaUpperDot, AlphaUpperNum, AlphaUpperUnderscore, AsciiChar,
    AsciiCharset, AsciiPrintable, AsciiStr, Dec, DecDot, Hex, HexLower, HexUpper, InvalidAsciiChar,
    astr,
};
#[cfg(feature = "alloc")]
use confined::{AsciiError, AsciiString, Confined, ConfinedAsciiError, Error};

#[test]
fn no_alloc_charsets_and_astr() {
    macro_rules! check_charset {
        ($($ty:ty => $expected_default:literal),+ $(,)?) => {{
            $(
                let def = <$ty>::default();
                let byte = u8::from(def);
                assert_eq!(byte, $expected_default);
                assert_eq!(char::from(def), byte as char);
                assert_eq!(<$ty>::try_from(byte), Ok(def));
                assert!(<$ty as AsciiCharset>::contains(byte));
                assert_eq!(
                    <$ty>::try_from(0xFFu8),
                    Err(InvalidAsciiChar::NonAsciiByte(0xFF))
                );
            )+
        }};
    }

    check_charset!(
        AsciiChar => b'A',
        AsciiPrintable => b'A',
        Dec => b'0',
        DecDot => b'0',
        Hex => b'0',
        HexUpper => b'0',
        HexLower => b'0',
        Alpha => b'A',
        AlphaDot => b'A',
        AlphaDash => b'A',
        AlphaUnderscore => b'A',
        AlphaUpper => b'A',
        AlphaUpperDot => b'A',
        AlphaUpperDash => b'A',
        AlphaUpperUnderscore => b'A',
        AlphaLower => b'a',
        AlphaLowerDot => b'a',
        AlphaLowerDash => b'a',
        AlphaLowerUnderscore => b'a',
        AlphaNum => b'A',
        AlphaUpperNum => b'A',
        AlphaLowerNum => b'a',
        AlphaNumDot => b'A',
        AlphaNumDash => b'A',
        AlphaNumUnderscore => b'A',
    );

    const HOST: AsciiStr<'static> = astr!("localhost");
    const HEX_CONST: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
    const IDENT_CONST: AsciiStr<'static, AlphaUnderscore, AlphaNumUnderscore> =
        astr!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);

    assert_eq!(HOST, "localhost");
    assert_eq!(HEX_CONST, "deadbeef");
    assert_eq!(IDENT_CONST, "my_field_1");
}

#[cfg(feature = "alloc")]
type Ascii<const MIN: usize, const MAX: usize> = Confined<AsciiString, MIN, MAX>;

#[cfg(feature = "alloc")]
fn ascii_of<const MIN: usize, const MAX: usize>(text: &str) -> Ascii<MIN, MAX> {
    text.parse().unwrap()
}

#[cfg(feature = "alloc")]
fn not_ascii(text: &str) -> AsciiError {
    AsciiStr::<AsciiChar>::try_from_str(text).unwrap_err()
}

#[cfg(feature = "alloc")]
mod error {
    use alloc::format;
    use alloc::string::ToString;

    use super::*;

    const CONFINEMENT: Error = Error::Oversize { len: 4, max_len: 3 };

    #[test]
    fn character_error_is_displayed_as_its_source() {
        let source = not_ascii("añ");
        assert_eq!(
            ConfinedAsciiError::Ascii(source).to_string(),
            source.to_string()
        );
    }

    #[test]
    fn confinement_error_is_displayed_as_its_source() {
        assert_eq!(
            ConfinedAsciiError::Confinement(CONFINEMENT).to_string(),
            CONFINEMENT.to_string()
        );
    }

    #[test]
    fn character_error_is_converted_from_its_source() {
        let source = not_ascii("añ");
        assert_eq!(
            ConfinedAsciiError::from(source),
            ConfinedAsciiError::Ascii(source)
        );
    }

    #[test]
    fn confinement_error_is_converted_from_its_source() {
        assert_eq!(
            ConfinedAsciiError::from(CONFINEMENT),
            ConfinedAsciiError::Confinement(CONFINEMENT)
        );
    }

    #[test]
    fn error_exposes_its_underlying_source() {
        let error: &dyn core::error::Error = &ConfinedAsciiError::Confinement(CONFINEMENT);
        assert!(error.source().is_some());
        let error: &dyn core::error::Error = &ConfinedAsciiError::Ascii(not_ascii("ñ"));
        assert!(error.source().is_some());
    }

    #[test]
    fn errors_are_copied_and_compared_by_value() {
        let error = ConfinedAsciiError::Confinement(CONFINEMENT);
        let copy = error;
        assert_eq!(error, copy);
        assert_ne!(error, ConfinedAsciiError::Ascii(not_ascii("ñ")));
        assert_ne!(
            ConfinedAsciiError::Ascii(not_ascii("ñ")),
            ConfinedAsciiError::Ascii(not_ascii("añ"))
        );
    }

    #[test]
    fn error_is_printed_for_debugging() {
        let text = format!("{:?}", ConfinedAsciiError::Confinement(CONFINEMENT));
        assert_eq!(text, "Confinement(Oversize { len: 4, max_len: 3 })");
    }
}

#[cfg(feature = "alloc")]
mod try_from_str {
    use super::*;

    fn convert<const MIN: usize, const MAX: usize>(
        text: &str,
    ) -> Result<Ascii<MIN, MAX>, ConfinedAsciiError> {
        <Ascii<MIN, MAX> as TryFrom<&str>>::try_from(text)
    }

    #[test]
    fn ascii_string_within_the_bounds_is_accepted() {
        assert_eq!(convert::<1, 8>("text").unwrap().as_str(), "text");
    }

    #[test]
    fn ascii_string_at_the_minimum_is_accepted() {
        assert_eq!(convert::<4, 8>("text").unwrap().as_str(), "text");
    }

    #[test]
    fn ascii_string_at_the_maximum_is_accepted() {
        assert_eq!(convert::<1, 4>("text").unwrap().as_str(), "text");
    }

    #[test]
    fn string_below_the_minimum_is_a_confinement_error() {
        assert_eq!(
            convert::<5, 8>("text"),
            Err(ConfinedAsciiError::Confinement(Error::Undersize {
                len: 4,
                min_len: 5
            }))
        );
    }

    #[test]
    fn string_above_the_maximum_is_a_confinement_error() {
        assert_eq!(
            convert::<1, 3>("text"),
            Err(ConfinedAsciiError::Confinement(Error::Oversize {
                len: 4,
                max_len: 3
            }))
        );
    }

    #[test]
    fn other_characters_are_a_character_error() {
        assert_eq!(
            convert::<1, 8>("añb"),
            Err(ConfinedAsciiError::Ascii(not_ascii("añb")))
        );
        assert_eq!(not_ascii("añb").valid_up_to(), 1);
    }

    #[test]
    fn length_is_checked_before_the_characters() {
        assert_eq!(
            convert::<1, 4>("ñññ"),
            Err(ConfinedAsciiError::Confinement(Error::Oversize {
                len: 6,
                max_len: 4
            }))
        );
    }

    #[test]
    fn length_of_a_rejected_string_is_counted_in_bytes() {
        assert_eq!(
            convert::<0, 1>("ñ"),
            Err(ConfinedAsciiError::Confinement(Error::Oversize {
                len: 2,
                max_len: 1
            }))
        );
        assert_eq!(
            convert::<2, 2>("ñ"),
            Err(ConfinedAsciiError::Ascii(not_ascii("ñ")))
        );
    }

    #[test]
    fn empty_string_fits_a_confinement_without_a_minimum() {
        assert!(convert::<0, 4>("").unwrap().is_empty());
    }

    #[test]
    fn empty_string_is_rejected_by_a_minimum() {
        assert_eq!(
            convert::<1, 4>(""),
            Err(ConfinedAsciiError::Confinement(Error::Undersize {
                len: 0,
                min_len: 1
            }))
        );
    }

    #[test]
    fn string_slice_is_converted_with_try_into() {
        let text: Result<Ascii<1, 4>, ConfinedAsciiError> = "text".try_into();
        assert_eq!(text.unwrap().as_str(), "text");
    }
}

#[cfg(feature = "alloc")]
mod from_str {
    use super::*;

    #[test]
    fn ascii_string_within_the_bounds_is_parsed() {
        let text: Ascii<1, 8> = "text".parse().unwrap();
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn string_out_of_the_bounds_is_not_parsed() {
        assert_eq!(
            "text".parse::<Ascii<5, 8>>(),
            Err(ConfinedAsciiError::Confinement(Error::Undersize {
                len: 4,
                min_len: 5
            }))
        );
        assert_eq!(
            "text".parse::<Ascii<1, 3>>(),
            Err(ConfinedAsciiError::Confinement(Error::Oversize {
                len: 4,
                max_len: 3
            }))
        );
    }

    #[test]
    fn other_characters_are_not_parsed() {
        assert_eq!(
            "te€t".parse::<Ascii<1, 8>>(),
            Err(ConfinedAsciiError::Ascii(not_ascii("te€t")))
        );
    }
}

#[cfg(feature = "alloc")]
mod try_from_string {
    use super::*;

    fn string(text: &str) -> AsciiString {
        AsciiString::try_from_str(text).unwrap()
    }

    #[test]
    fn string_within_the_bounds_is_wrapped() {
        let text = Ascii::<1, 4>::try_from(string("text")).unwrap();
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn string_below_the_minimum_is_rejected() {
        assert_eq!(
            Ascii::<5, 8>::try_from(string("text")),
            Err(Error::Undersize { len: 4, min_len: 5 })
        );
    }

    #[test]
    fn string_above_the_maximum_is_rejected() {
        assert_eq!(
            Ascii::<1, 3>::try_from(string("text")),
            Err(Error::Oversize { len: 4, max_len: 3 })
        );
    }
}

#[cfg(feature = "alloc")]
mod try_from_iter {
    use super::*;

    #[test]
    fn characters_are_collected_in_order() {
        let text = Ascii::<1, 3>::try_from_iter([AsciiChar::b, AsciiChar::a]).unwrap();
        assert_eq!(text.as_str(), "ba");
    }

    #[test]
    fn character_above_the_maximum_is_reported_with_the_length_it_makes() {
        assert_eq!(
            Ascii::<0, 2>::try_from_iter([AsciiChar::a; 5]),
            Err(Error::Oversize { len: 3, max_len: 2 })
        );
    }

    #[test]
    fn too_few_characters_are_reported_when_the_iterator_ends() {
        assert_eq!(
            Ascii::<2, 3>::try_from_iter([AsciiChar::a]),
            Err(Error::Undersize { len: 1, min_len: 2 })
        );
    }
}

#[cfg(feature = "alloc")]
mod with {
    use super::*;

    #[test]
    fn single_character_makes_a_string() {
        let text = Ascii::<1, 1>::with(AsciiChar::a);
        assert_eq!(text.as_str(), "a");
        assert_eq!(text.len(), 1);
    }
}

#[cfg(feature = "alloc")]
mod push {
    use super::*;

    #[test]
    fn character_is_added_below_the_maximum() {
        let mut text = ascii_of::<0, 3>("ab");
        assert_eq!(text.push(AsciiChar::c), Ok(()));
        assert_eq!(text.as_str(), "abc");
    }

    #[test]
    fn character_is_refused_at_the_maximum() {
        let mut text = ascii_of::<0, 2>("ab");
        assert_eq!(
            text.push(AsciiChar::c),
            Err(Error::Oversize { len: 2, max_len: 2 })
        );
        assert_eq!(text.as_str(), "ab");
    }

    #[test]
    fn character_is_refused_by_a_zero_maximum() {
        let mut text = Ascii::<0, 0>::new();
        assert_eq!(
            text.push(AsciiChar::a),
            Err(Error::Oversize { len: 0, max_len: 0 })
        );
        assert!(text.is_empty());
    }
}

#[cfg(feature = "alloc")]
mod extend {
    use super::*;

    #[test]
    fn fitting_characters_are_added() {
        let mut text = ascii_of::<0, 3>("a");
        assert_eq!(text.extend([AsciiChar::b, AsciiChar::c]), Ok(()));
        assert_eq!(text.as_str(), "abc");
    }

    #[test]
    fn characters_before_the_one_which_does_not_fit_are_kept() {
        let mut text = ascii_of::<0, 3>("a");
        assert_eq!(
            text.extend([AsciiChar::b, AsciiChar::c, AsciiChar::d]),
            Err(Error::Oversize { len: 3, max_len: 3 })
        );
        assert_eq!(text.as_str(), "abc");
    }
}

#[cfg(feature = "alloc")]
mod pop {
    use super::*;

    #[test]
    fn last_character_is_returned() {
        let mut text = ascii_of::<0, 3>("ab");
        assert_eq!(text.pop(), Some(AsciiChar::b));
        assert_eq!(text.as_str(), "a");
    }

    #[test]
    fn characters_are_returned_from_the_end_until_the_string_is_empty() {
        let mut text = ascii_of::<0, 3>("ab");
        assert_eq!(text.pop(), Some(AsciiChar::b));
        assert_eq!(text.pop(), Some(AsciiChar::a));
        assert_eq!(text.pop(), None);
        assert!(text.is_empty());
    }

    #[test]
    fn empty_string_returns_nothing() {
        let mut text = Ascii::<0, 3>::new();
        assert_eq!(text.pop(), None);
        assert!(text.is_empty());
    }
}

#[cfg(feature = "alloc")]
mod remove {
    use super::*;

    #[test]
    fn character_at_the_index_is_returned_and_the_rest_is_shifted() {
        let mut text = ascii_of::<1, 4>("text");
        assert_eq!(text.remove(1), Ok(AsciiChar::e));
        assert_eq!(text.as_str(), "txt");
    }

    #[test]
    fn first_and_last_characters_are_removed() {
        let mut text = ascii_of::<1, 4>("text");
        assert_eq!(text.remove(0), Ok(AsciiChar::t));
        assert_eq!(text.remove(2), Ok(AsciiChar::t));
        assert_eq!(text.as_str(), "ex");
    }

    #[test]
    fn index_equal_to_the_length_is_out_of_boundary() {
        let mut text = ascii_of::<1, 4>("text");
        assert_eq!(
            text.remove(4),
            Err(Error::OutOfBoundary { index: 4, len: 4 })
        );
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn largest_index_is_out_of_boundary() {
        let mut text = ascii_of::<1, 4>("text");
        assert_eq!(
            text.remove(usize::MAX),
            Err(Error::OutOfBoundary {
                index: usize::MAX,
                len: 4
            })
        );
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn character_is_kept_at_the_minimum() {
        let mut text = ascii_of::<4, 8>("text");
        assert_eq!(text.remove(0), Err(Error::Undersize { len: 4, min_len: 4 }));
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn index_is_checked_before_the_minimum() {
        let mut text = ascii_of::<4, 8>("text");
        assert_eq!(
            text.remove(4),
            Err(Error::OutOfBoundary { index: 4, len: 4 })
        );
        assert_eq!(text.as_str(), "text");
    }

    #[test]
    fn only_character_is_removed_without_a_minimum() {
        let mut text = ascii_of::<0, 4>("a");
        assert_eq!(text.remove(0), Ok(AsciiChar::a));
        assert!(text.is_empty());
    }

    #[test]
    fn empty_string_has_no_character_to_remove() {
        let mut text = Ascii::<0, 4>::new();
        assert_eq!(
            text.remove(0),
            Err(Error::OutOfBoundary { index: 0, len: 0 })
        );
    }
}

#[cfg(feature = "alloc")]
mod clear {
    use super::*;

    #[test]
    fn all_characters_are_removed() {
        let mut text = ascii_of::<0, 4>("text");
        text.clear();
        assert!(text.is_empty());
    }
}

#[cfg(feature = "alloc")]
mod first_last {
    use super::*;

    #[test]
    fn ends_of_a_string_are_returned() {
        let text = ascii_of::<1, 4>("abc");
        assert_eq!(text.first(), AsciiChar::a);
        assert_eq!(text.last(), AsciiChar::c);
    }

    #[test]
    fn single_character_is_at_both_ends() {
        let text = ascii_of::<1, 4>("a");
        assert_eq!(text.first(), AsciiChar::a);
        assert_eq!(text.last(), AsciiChar::a);
    }

    #[test]
    fn ends_are_changed_in_place() {
        let mut text = ascii_of::<1, 4>("abc");
        assert_eq!(text.set_first(AsciiChar::x), AsciiChar::a);
        assert_eq!(text.set_last(AsciiChar::z), AsciiChar::c);
        assert_eq!(text.as_str(), "xbz");
        assert_eq!(text.len(), 3);
    }
}

#[cfg(feature = "alloc")]
mod display {
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn string_is_displayed_as_its_content() {
        assert_eq!(ascii_of::<1, 4>("text").to_string(), "text");
    }

    #[test]
    fn length_is_the_number_of_characters() {
        let text = ascii_of::<0, 255>("text");
        assert_eq!(text.len(), 4);
        assert_eq!(text.len_u8(), 4);
    }
}

#[cfg(feature = "alloc")]
mod restricted_subsets {
    use alloc::string::{String, ToString};
    use core::borrow::Borrow;
    use core::str::FromStr;

    use confined::{
        ConfinedAscii, LargeAscii, MediumAscii, NonEmptyAscii, SmallAscii, TinyAscii, ascii,
        confined_ascii, medium_ascii, small_ascii, tiny_ascii,
    };

    use super::*;

    #[test]
    fn utf8_and_subset_validation() {
        type Ident = Confined<AsciiString<AlphaUpper, Alpha>, 1, 16>;

        assert_eq!(
            Ident::from_str("Юникод"),
            Err(ConfinedAsciiError::Ascii(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::NonAsciiChar('Ю'),
            }))
        );
        assert_eq!(
            Ident::from_str("Uникод"),
            Err(ConfinedAsciiError::Ascii(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::NonAsciiChar('н'),
            }))
        );
        assert_eq!(
            Ident::from_str("1abc"),
            Err(ConfinedAsciiError::Ascii(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::One,
                    charset: "AlphaUpper",
                },
            }))
        );
        assert_eq!(
            Ident::from_str(""),
            Err(ConfinedAsciiError::Confinement(Error::Undersize {
                len: 0,
                min_len: 1,
            }))
        );
    }

    #[test]
    fn constructors_defaults_conversions_and_mutations() {
        assert_eq!(
            Confined::<AsciiString<AlphaUpper, AlphaNumUnderscore>, 0, 8>::default().as_str(),
            ""
        );
        assert_eq!(
            Confined::<AsciiString<AlphaUpper, DecDot>, 0, 8>::with_capacity(4).as_str(),
            ""
        );
        assert_eq!(
            Confined::<AsciiString<AlphaUpper, DecDot>, 0, 8>::try_with_capacity(4)
                .unwrap()
                .as_str(),
            ""
        );

        type Id = Confined<AsciiString<AlphaUpper, AlphaNum>, 1, 8>;

        let from_str_val: Id = "Ab1".parse().unwrap();
        let from_string = Id::try_from_str("Ab1").unwrap();
        let from_owned_str: Id = String::from("Ab1").try_into().unwrap();
        let from_bytes = Id::try_from_bytes(b"Ab1").unwrap();
        let from_vec: Id = b"Ab1".to_vec().try_into().unwrap();
        let from_ascii_str = Id::try_from_ascii_str(astr!("Ab1", AlphaUpper, AlphaNum)).unwrap();
        let from_ascii_string = Id::try_from(ascii!("Ab1", AlphaUpper, AlphaNum)).unwrap();
        let from_macro: Id = confined_ascii!("Ab1", AlphaUpper, AlphaNum);

        assert_eq!(from_str_val, from_string);
        assert_eq!(from_str_val, from_owned_str);
        assert_eq!(from_str_val, from_bytes);
        assert_eq!(from_str_val, from_vec);
        assert_eq!(from_str_val, from_ascii_str);
        assert_eq!(from_str_val, from_ascii_string);
        assert_eq!(from_str_val, from_macro);

        assert_eq!(from_str_val.len(), 3);
        assert_eq!(from_str_val.len_u8(), 3);
        assert_eq!(from_str_val.len_u16(), 3);
        assert_eq!(u32::from(from_str_val.len_u24()), 3);
        assert_eq!(from_str_val.len_u32(), 3);
        assert_eq!(from_str_val.first(), AlphaUpper::A);
        assert_eq!(from_str_val.last_ascii(), AsciiChar::One);
        assert_eq!(<Id as AsRef<str>>::as_ref(&from_str_val), "Ab1");
        assert_eq!(<Id as AsRef<[u8]>>::as_ref(&from_str_val), b"Ab1");
        assert_eq!(<Id as Borrow<str>>::borrow(&from_str_val), "Ab1");
        assert_eq!(from_str_val.to_string(), "Ab1");

        let widened: Confined<AsciiString<AlphaUpper, AlphaNum>, 0, 16> =
            from_str_val.clone().widen();
        assert_eq!(widened, "Ab1");
        let into_unrestricted: Confined<AsciiString, 1, 8> = from_str_val.clone().into_ascii();
        assert_eq!(into_unrestricted, "Ab1");
        assert_eq!(String::from(from_str_val), "Ab1");

        let mut opt = Confined::<AsciiString<AlphaUpper, AlphaNum>, 0, 4>::new();
        assert!(opt.try_push('1').is_err());
        opt.try_push('A').unwrap();
        opt.try_push('1').unwrap();
        opt.try_push_str("b2").unwrap();
        assert_eq!(
            opt.try_push('3'),
            Err(ConfinedAsciiError::Confinement(Error::Oversize {
                len: 4,
                max_len: 4,
            }))
        );
        // Removing index 0 when index 1 is '1' violates leading `AlphaUpper`
        assert_eq!(
            opt.try_remove(0),
            Err(ConfinedAsciiError::Ascii(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::One,
                    charset: "AlphaUpper",
                },
            }))
        );
        assert_eq!(opt, "A1b2");
        assert_eq!(opt.try_remove(1), Ok(AsciiChar::One));
        assert_eq!(opt.pop_ascii(), Some(AsciiChar::Two));
        opt.clear();
        assert!(opt.is_empty());

        let tiny: TinyAscii<AlphaLower> = tiny_ascii!("abc", AlphaLower);
        let small: SmallAscii<Dec> = small_ascii!("12345", Dec);
        let medium: MediumAscii<HexUpper> = medium_ascii!("DEADBEEF", HexUpper);
        let large: LargeAscii<HexLower> = confined_ascii!("cafebabe", HexLower);
        let custom: ConfinedAscii<1, 32, AlphaUnderscore, AlphaNumUnderscore> =
            confined_ascii!("_ident_01", AlphaUnderscore, AlphaNumUnderscore);
        let non_empty: NonEmptyAscii<16, AsciiPrintable> =
            confined_ascii!("Hello, world!", AsciiPrintable);

        assert_eq!(tiny, "abc");
        assert_eq!(small, "12345");
        assert_eq!(medium, "DEADBEEF");
        assert_eq!(large, "cafebabe");
        assert_eq!(custom, "_ident_01");
        assert_eq!(non_empty, "Hello, world!");

        let mut hex = TinyAscii::<HexLower>::from_checked(ascii!("ab", HexLower));
        assert_eq!(hex.set(1, HexLower::f), Ok(HexLower::b));
        assert_eq!(
            hex.set(2, HexLower::Zero),
            Err(Error::OutOfBoundary { index: 2, len: 2 })
        );
        hex.insert(1, HexLower::Zero).unwrap();
        assert_eq!(hex, "a0f");

        let mut bounded: Confined<AsciiString<AlphaUpper, AlphaNum>, 2, 4> =
            confined_ascii!("A1b", AlphaUpper, AlphaNum);
        bounded.try_insert(1, '2').unwrap();
        assert_eq!(bounded, "A21b");
        assert_eq!(bounded.try_pop(), Ok(AsciiChar::b));
        assert_eq!(bounded.try_pop(), Ok(AsciiChar::One));
        assert_eq!(
            bounded.try_pop(),
            Err(Error::Undersize { len: 2, min_len: 2 })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn try_from_read_enforces_bounds_and_charset() {
        use std::io::{Cursor, ErrorKind};

        type Ident = Confined<AsciiString<AlphaUpper, AlphaNum>, 2, 5>;

        let ok = Ident::try_from_read(Cursor::new(b"Ab1")).unwrap();
        assert_eq!(ok, "Ab1");

        let short = Ident::try_from_read(Cursor::new(b"A")).unwrap_err();
        assert_eq!(short.kind(), ErrorKind::UnexpectedEof);

        let long = Ident::try_from_read(Cursor::new(b"Ab1234")).unwrap_err();
        assert_eq!(long.kind(), ErrorKind::UnexpectedEof);

        let bad_charset = Ident::try_from_read(Cursor::new(b"1ab")).unwrap_err();
        assert_eq!(bad_charset.kind(), ErrorKind::InvalidData);
    }

    #[cfg(all(feature = "serde", not(target_os = "none")))]
    #[test]
    fn serde_json_roundtrip_and_validation() {
        type Tag = Confined<AsciiString<AlphaUpper, AlphaNumUnderscore>, 2, 8>;

        let tag: Tag = confined_ascii!("RGB_20", AlphaUpper, AlphaNumUnderscore);
        let json = serde_json::to_string(&tag).unwrap();
        assert_eq!(json, "\"RGB_20\"");
        let decoded: Tag = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, tag);

        assert!(serde_json::from_str::<Tag>("\"a_bad\"").is_err());
        assert!(serde_json::from_str::<Tag>("\"A\"").is_err());
        assert!(serde_json::from_str::<Tag>("\"ABCDEFGHI\"").is_err());
    }
}

#[cfg(feature = "alloc")]
mod ascii_conversion_and_mutation {
    use alloc::string::String;
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn typed_and_raw_inputs_validate_without_changing_content() {
        type Tag = confined::ConfinedAscii<1, 4, AlphaUpper, AlphaNum>;
        let text = "A12";
        let tag: Tag = text.as_bytes().try_into().unwrap();
        let view = astr!("A12", AlphaUpper, AlphaNum);
        let from_view: Tag = view.try_into().unwrap();
        assert_eq!(tag, from_view);
        assert_eq!(tag, view);
        assert_eq!(tag, *text);
        assert_eq!(tag, text);
        assert_eq!(tag, String::from(text));
        let ascii: AsciiString<AlphaUpper, AlphaNum> = tag.clone().into();
        assert_eq!(tag, ascii);
        assert_eq!(Vec::<u8>::from(tag), text.as_bytes());
        let err = TryInto::<Tag>::try_into(String::from("A!")).unwrap_err();
        assert!(matches!(
            err,
            ConfinedAsciiError::Ascii(AsciiError { pos: 1, .. })
        ));
        assert!(matches!(
            TryInto::<Tag>::try_into(Vec::from(&b"1a"[..])),
            Err(ConfinedAsciiError::Ascii(AsciiError { pos: 0, .. }))
        ));
    }

    #[test]
    fn extending_and_inserting_are_atomic_for_distinct_charsets() {
        let mut tag = confined::ConfinedAscii::<0, 4, AlphaUpper, Dec>::new();
        tag.try_push_str("").unwrap();
        assert!(tag.try_push_str("1").is_err());
        tag.try_push_str("A1").unwrap();
        assert!(matches!(
            tag.try_insert(0, 'B'),
            Err(ConfinedAsciiError::Ascii(AsciiError { pos: 1, .. }))
        ));
        assert_eq!(
            tag.try_insert(3, '2'),
            Err(Error::OutOfBoundary { index: 3, len: 2 }.into())
        );
        assert!(tag.try_push_str("2A").is_err());
        assert_eq!(
            tag.try_push_str("234"),
            Err(Error::Oversize { len: 2, max_len: 4 }.into())
        );
        assert_eq!(tag, "A1");
        tag.try_push_str("23").unwrap();
        tag.try_push_str("").unwrap();
        assert_eq!(tag, "A123");
        let mut letters = confined::ConfinedAscii::<0, 4, Alpha>::new();
        assert_eq!(
            letters.insert(1, Alpha::A),
            Err(Error::OutOfBoundary { index: 1, len: 0 })
        );
        assert!(letters.is_empty());
    }
}
