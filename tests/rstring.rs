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

//! Integration tests for [`RString`], [`InvalidRString`],
//! [`RestrictedCharSet`], character sets, aliases, and the [`rstr!`] macro.

#![cfg(feature = "ascii")]

use core::borrow::Borrow;
use core::error::Error as CoreError;
use core::str::FromStr;

use confined::ascii::{AsAsciiStr, AsciiChar, AsciiString};
use confined::{
    Alpha, AlphaCaps, AlphaCapsDash, AlphaCapsDot, AlphaCapsLodash, AlphaCapsNum, AlphaDash,
    AlphaDot, AlphaLodash, AlphaNum, AlphaNumDash, AlphaNumDot, AlphaNumLodash, AlphaSmall,
    AlphaSmallDash, AlphaSmallDot, AlphaSmallLodash, AsciiPrintable, AsciiSym, CharsetError,
    Confined, ConfinedRString, Dec, DecDot, Error, HexDecCaps, HexDecSmall, InvalidRString,
    LargeRString, MediumRString, NonEmptyRString, RString, RestrictedCharSet, SmallRString,
    TinyRString, rstr,
};

#[test]
fn invalid_rstring_display_and_conversions() {
    assert_eq!(
        InvalidRString::Empty.to_string(),
        "must contain at least one character."
    );
    assert_eq!(
        InvalidRString::DisallowedFirst("1abc".to_owned(), '1').to_string(),
        "string '1abc' must not start with character '1'."
    );
    assert_eq!(
        InvalidRString::InvalidChar("ab!c".to_owned(), '!', 2).to_string(),
        "string 'ab!c' contains invalid character '!' at position 2."
    );
    assert_eq!(
        InvalidRString::NonAsciiChar.to_string(),
        "string contains non-ASCII character(s)."
    );
    let conf_err = Error::Oversize { len: 9, max_len: 8 };
    let wrapped = InvalidRString::from(conf_err);
    assert_eq!(wrapped.to_string(), "string has invalid length.");
    assert!(wrapped.source().is_some());
    assert!(InvalidRString::Empty.source().is_none());

    let as_err = "ñ".as_ascii_str().unwrap_err();
    assert_eq!(InvalidRString::from(as_err), InvalidRString::NonAsciiChar);
    let from_err = AsciiString::from_ascii(b"\xFF".to_vec()).unwrap_err();
    assert_eq!(InvalidRString::from(from_err), InvalidRString::NonAsciiChar);
}

#[test]
fn all_charsets_default_display_and_conversions() {
    macro_rules! check_charset {
        ($($ty:ty => $expected_default:literal),+ $(,)?) => {{
            $(
                let def = <$ty>::default();
                let byte = u8::from(def);
                assert_eq!(byte, $expected_default);
                assert_eq!(def.to_string().as_bytes(), &[byte]);
                assert_eq!(char::from(def), byte as char);
                assert_eq!(<$ty>::try_from(byte), Ok(def));
                assert!(<$ty as RestrictedCharSet>::contains(byte));
                assert_eq!(<$ty>::try_from(0xFFu8), Err(CharsetError(0xFF)));
            )+
        }};
    }

    check_charset!(
        AsciiSym => b'A',
        AsciiPrintable => b'A',
        AlphaCaps => b'A',
        AlphaCapsDot => b'.',
        AlphaCapsDash => b'-',
        AlphaCapsLodash => b'_',
        AlphaSmall => b'a',
        AlphaSmallDot => b'.',
        AlphaSmallDash => b'-',
        AlphaSmallLodash => b'_',
        Alpha => b'A',
        AlphaDot => b'.',
        AlphaDash => b'-',
        AlphaLodash => b'_',
        Dec => b'0',
        DecDot => b'.',
        HexDecCaps => b'0',
        HexDecSmall => b'0',
        AlphaCapsNum => b'A',
        AlphaNum => b'A',
        AlphaNumDot => b'.',
        AlphaNumDash => b'-',
        AlphaNumLodash => b'_',
    );

    // AsciiSym accepts all 0x00..=0x7F and rejects >= 0x80
    for b in 0u8..=0x7F {
        let sym = AsciiSym::try_from(b).unwrap();
        assert_eq!(sym.as_byte(), b);
        assert_eq!(AsciiChar::from(sym).as_byte(), b);
    }
    assert_eq!(AsciiSym::try_from(0x80), Err(CharsetError(0x80)));

    // AsciiPrintable rejects 0x00..=0x1F, 0x7F, >= 0x80 and accepts 0x20..=0x7E
    for b in 0u8..=0x1F {
        assert_eq!(AsciiPrintable::try_from(b), Err(CharsetError(b)));
    }
    assert_eq!(AsciiPrintable::try_from(0x7F), Err(CharsetError(0x7F)));
    assert_eq!(AsciiPrintable::try_from(0x80), Err(CharsetError(0x80)));
    for b in b' '..=b'~' {
        let ch = AsciiPrintable::try_from(b).unwrap();
        assert_eq!(ch.as_byte(), b);
        assert_eq!(
            AsciiPrintable::try_from(AsciiChar::from_ascii(b).unwrap()),
            Ok(ch)
        );
    }
}

#[test]
fn rstring_utf8_and_character_validation() {
    let s = "Юникод";
    assert_eq!(
        RString::<AlphaCaps, Alpha, 1, 8>::from_str(s).unwrap_err(),
        InvalidRString::DisallowedFirst(s.to_owned(), 'Ю')
    );

    let s = "Uникод";
    assert_eq!(
        RString::<AlphaCaps, Alpha, 1, 8>::from_str(s).unwrap_err(),
        InvalidRString::InvalidChar(s.to_owned(), 'н', 1)
    );

    assert_eq!(
        RString::<AlphaCaps, AlphaNum, 1, 8>::from_str(""),
        Err(InvalidRString::Empty)
    );
    assert_eq!(
        RString::<AlphaCaps, AlphaNum, 2, 4>::from_str("A"),
        Err(InvalidRString::Confinement(Error::Undersize {
            len: 1,
            min_len: 2
        }))
    );
    assert_eq!(
        RString::<AlphaCaps, AlphaNum, 1, 4>::from_str("Abcd1"),
        Err(InvalidRString::Confinement(Error::Oversize {
            len: 5,
            max_len: 4
        }))
    );
}

#[test]
fn rstring_constructors_conversions_and_formatting() {
    type Id = RString<AlphaCaps, AlphaNum, 1, 8>;

    let from_static = Id::from("Ab1");
    let from_str_val: Id = "Ab1".parse().unwrap();
    let from_string = Id::try_from(String::from("Ab1")).unwrap();
    let from_vec = Id::try_from(b"Ab1".to_vec()).unwrap();
    let from_slice = Id::try_from(&b"Ab1"[..]).unwrap();
    let from_ascii = Id::try_from(AsciiString::from_ascii("Ab1").unwrap()).unwrap();
    let from_confined =
        Id::try_from("Ab1".parse::<Confined<AsciiString, 1, 8>>().unwrap()).unwrap();
    let from_macro: Id = rstr!("Ab{}", 1);

    assert_eq!(from_static, from_str_val);
    assert_eq!(from_static, from_string);
    assert_eq!(from_static, from_vec);
    assert_eq!(from_static, from_slice);
    assert_eq!(from_static, from_ascii);
    assert_eq!(from_static, from_confined);
    assert_eq!(from_static, from_macro);

    assert_eq!(from_static.len(), 3);
    assert_eq!(from_static.len_u8(), 3);
    assert_eq!(from_static.len_u16(), 3);
    assert_eq!(u32::from(from_static.len_u24()), 3);
    assert_eq!(from_static.len_u32(), 3);
    assert!(!from_static.is_empty());
    assert_eq!(from_static.first(), AlphaCaps::A);
    assert_eq!(*from_static.last(), AsciiChar::_1);
    assert_eq!(<Id as AsRef<str>>::as_ref(&from_static), "Ab1");
    assert_eq!(<Id as AsRef<[u8]>>::as_ref(&from_static), b"Ab1");
    assert_eq!(<Id as Borrow<str>>::borrow(&from_static), "Ab1");
    assert_eq!(from_static.to_string(), "Ab1");
    assert_eq!(
        format!("{from_static:?}"),
        "RString<AlphaCaps, AlphaNum[1..8]>(\"Ab1\")"
    );

    let same = RString::<AlphaNum, AlphaNum, 1, 8>::from("Ab1");
    assert_eq!(format!("{same:?}"), "RString<AlphaNum[1..8]>(\"Ab1\")");

    let widened: RString<AlphaCaps, AlphaNum, 0, 16> = from_static.clone().widen();
    assert_eq!(widened.as_str(), "Ab1");
    assert_eq!(String::from(from_static.clone()), "Ab1");
    assert_eq!(AsciiString::from(from_static.clone()).as_str(), "Ab1");
    assert_eq!(from_static.release().as_str(), "Ab1");
}

#[test]
fn rstring_mutation_preserves_charset_and_bounds() {
    assert_eq!(
        RString::<AlphaCaps, AlphaNumLodash, 0, 8>::default().as_str(),
        ""
    );
    assert_eq!(
        RString::<AlphaCaps, AlphaNumLodash, 3, 8>::default().as_str(),
        "A__"
    );

    let mut opt = RString::<AlphaCaps, AlphaNum, 0, 4>::new();
    assert!(opt.is_empty());
    // First character must satisfy AlphaCaps, not AlphaNum
    assert_eq!(
        opt.push('1'),
        Err(InvalidRString::DisallowedFirst("1".to_owned(), '1'))
    );
    opt.push('A').unwrap();
    opt.push('1').unwrap();
    opt.push('b').unwrap();
    opt.push('2').unwrap();
    assert_eq!(
        opt.push('3'),
        Err(InvalidRString::Confinement(Error::Oversize {
            len: 4,
            max_len: 4
        }))
    );
    assert_eq!(
        opt.push('!'),
        Err(InvalidRString::InvalidChar("A1b2!".to_owned(), '!', 4))
    );
    // Removing index 0 when index 1 is '1' would violate C1 = AlphaCaps
    assert_eq!(
        opt.remove(0),
        Err(InvalidRString::DisallowedFirst("1b2".to_owned(), '1'))
    );
    assert_eq!(opt.as_str(), "A1b2");
    // Removing index 1 leaves "Ab2", then removing index 0 leaves "b2" ->
    // disallowed ('b' not AlphaCaps)
    assert_eq!(opt.remove(1), Ok(AsciiChar::_1));
    assert_eq!(
        opt.remove(0),
        Err(InvalidRString::DisallowedFirst("b2".to_owned(), 'b'))
    );
    assert_eq!(opt.pop(), Some(AsciiChar::_2));
    opt.clear();
    assert!(opt.is_empty());

    let mut non_empty = RString::<AlphaCaps, AlphaCaps, 2, 4>::from("AB");
    assert_eq!(
        non_empty.remove(0),
        Err(InvalidRString::Confinement(Error::Undersize {
            len: 2,
            min_len: 2
        }))
    );
    assert_eq!(
        non_empty.remove(5),
        Err(InvalidRString::Confinement(Error::OutOfBoundary {
            index: 5,
            len: 2
        }))
    );
    non_empty.push('C').unwrap();
    assert_eq!(non_empty.remove(0), Ok(AsciiChar::A));
    assert_eq!(non_empty.as_str(), "BC");
}

#[test]
fn rstring_aliases_and_macro() {
    let tiny: TinyRString<AlphaSmall> = rstr!("abc");
    let small: SmallRString<Dec> = rstr!("12345");
    let medium: MediumRString<HexDecCaps> = rstr!("DEADBEEF");
    let large: LargeRString<HexDecSmall> = rstr!("cafebabe");
    let custom: ConfinedRString<AlphaLodash, AlphaNumLodash, 1, 32> = rstr!("_ident_01");
    let non_empty: NonEmptyRString<AsciiPrintable, AsciiPrintable, 16> = rstr!("Hello, world!");

    assert_eq!(tiny.as_str(), "abc");
    assert_eq!(small.as_str(), "12345");
    assert_eq!(medium.as_str(), "DEADBEEF");
    assert_eq!(large.as_str(), "cafebabe");
    assert_eq!(custom.as_str(), "_ident_01");
    assert_eq!(non_empty.as_str(), "Hello, world!");
}

#[cfg(feature = "serde")]
#[test]
fn rstring_serde_roundtrip_and_validation() {
    type Tag = RString<AlphaCaps, AlphaNumLodash, 2, 8>;

    let tag = Tag::from("RGB_20");
    let json = serde_json::to_string(&tag).unwrap();
    assert_eq!(json, "\"RGB_20\"");
    let decoded: Tag = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, tag);

    assert!(serde_json::from_str::<Tag>("\"a_bad\"").is_err());
    assert!(serde_json::from_str::<Tag>("\"A\"").is_err());
    assert!(serde_json::from_str::<Tag>("\"ABCDEFGHI\"").is_err());
}
