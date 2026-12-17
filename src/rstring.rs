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

//! Confined ASCII strings restricted to compile-time character sets.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::any;
use core::borrow::Borrow;
use core::fmt::{self, Debug, Display, Formatter};
use core::marker::PhantomData;
use core::ops::Deref;
use core::str::FromStr;

use amplify_num::u24;
use ascii::{AsAsciiStrError, AsciiChar, AsciiString, FromAsciiError};

use crate::charset::RestrictedCharSet;
use crate::{Confined, Error, ONE, U8MAX, ZERO};

fn short_type_name<T>() -> String {
    let raw = any::type_name::<T>();
    let mut out = String::with_capacity(raw.len());
    for seg in raw.split([',', '<', '>', '(', ')', '&']) {
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        let ident = seg.rsplit_once("::").map(|(_, n)| n.trim()).unwrap_or(seg);
        out.push_str(ident);
    }
    out
}

/// Errors generated when constructing or mutating an [`RString`].
#[derive(Clone, Eq, PartialEq, Hash, Debug)]
pub enum InvalidRString {
    /// Must contain at least one character.
    Empty,

    /// String `{0}` must not start with character `{1}`.
    DisallowedFirst(String, char),

    /// String `{0}` contains invalid character `{1}` at position `{2}`.
    InvalidChar(String, char, usize),

    /// String contains non-ASCII character(s).
    NonAsciiChar,

    /// String has invalid length.
    Confinement(Error),
}

impl Display for InvalidRString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            InvalidRString::Empty => f.write_str("must contain at least one character."),
            InvalidRString::DisallowedFirst(s, ch) => {
                write!(f, "string '{s}' must not start with character '{ch}'.")
            }
            InvalidRString::InvalidChar(s, ch, pos) => {
                write!(
                    f,
                    "string '{s}' contains invalid character '{ch}' at position {pos}."
                )
            }
            InvalidRString::NonAsciiChar => f.write_str("string contains non-ASCII character(s)."),
            InvalidRString::Confinement(_) => f.write_str("string has invalid length."),
        }
    }
}

impl core::error::Error for InvalidRString {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            InvalidRString::Confinement(err) => Some(err),
            _ => None,
        }
    }
}

impl From<AsAsciiStrError> for InvalidRString {
    #[inline]
    fn from(_: AsAsciiStrError) -> Self {
        InvalidRString::NonAsciiChar
    }
}

impl<O> From<FromAsciiError<O>> for InvalidRString {
    #[inline]
    fn from(_: FromAsciiError<O>) -> Self {
        InvalidRString::NonAsciiChar
    }
}

impl From<Error> for InvalidRString {
    #[inline]
    fn from(err: Error) -> Self {
        InvalidRString::Confinement(err)
    }
}

/// Confined ASCII string whose first character is restricted to
/// [`RestrictedCharSet`] `C1` and whose subsequent characters are restricted to
/// `C`.
///
/// Length bounds `MIN..=MAX` are enforced at construction and on every
/// size-changing operation through an inner [`Confined<AsciiString, MIN,
/// MAX>`].
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct RString<
    C1: RestrictedCharSet,
    C: RestrictedCharSet = C1,
    const MIN: usize = ONE,
    const MAX: usize = U8MAX,
> {
    s: Confined<AsciiString, MIN, MAX>,
    first: PhantomData<C1>,
    rest: PhantomData<C>,
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MAX: usize> RString<C1, C, ZERO, MAX> {
    /// Constructs an empty restricted string (`MIN == 0`).
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Constructs an empty restricted string with pre-allocated capacity capped
    /// at `MAX`.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            s: Confined::with_capacity(capacity),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Removes all characters from this restricted string (`MIN == 0`).
    #[inline]
    pub fn clear(&mut self) {
        self.s.clear();
    }

    /// Removes and returns the last character, or [`None`] if empty (`MIN ==
    /// 0`).
    #[inline]
    pub fn pop(&mut self) -> Option<AsciiChar> {
        self.s.pop()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    RString<C1, C, MIN, MAX>
{
    /// Validates that `bytes` satisfies `C1`, `C`, ASCII, and `MIN..=MAX`
    /// without allocating an [`AsciiString`].
    pub fn check_bytes(bytes: &[u8]) -> Result<(), InvalidRString> {
        const {
            assert!(
                MIN <= MAX,
                "the lower bound of the confinement exceeds its upper bound"
            )
        };
        if bytes.is_empty() && MIN == 0 {
            return Ok(());
        }
        let mut iter = bytes.iter();
        let Some(&first) = iter.next() else {
            return Err(InvalidRString::Empty);
        };
        if C1::try_from(first).is_err() {
            let utf8 = String::from_utf8_lossy(bytes);
            let ch = utf8.chars().next().unwrap_or('?');
            return Err(InvalidRString::DisallowedFirst(utf8.into_owned(), ch));
        }
        if let Some(pos) = iter.position(|&ch| C::try_from(ch).is_err()) {
            let utf8 = String::from_utf8_lossy(bytes);
            let ch = utf8.chars().nth(pos + 1).unwrap_or('?');
            return Err(InvalidRString::InvalidChar(utf8.into_owned(), ch, pos + 1));
        }
        if !bytes.is_ascii() {
            return Err(InvalidRString::NonAsciiChar);
        }
        Confined::<AsciiString, MIN, MAX>::check_len(bytes.len())?;
        Ok(())
    }

    /// Validates that `s` satisfies `C1`, `C`, ASCII, and `MIN..=MAX` without
    /// allocating an [`AsciiString`].
    pub fn check_str(s: &str) -> Result<(), InvalidRString> {
        const {
            assert!(
                MIN <= MAX,
                "the lower bound of the confinement exceeds its upper bound"
            )
        };
        let bytes = s.as_bytes();
        if bytes.is_empty() && MIN == 0 {
            return Ok(());
        }
        let mut iter = bytes.iter();
        let Some(&first) = iter.next() else {
            return Err(InvalidRString::Empty);
        };
        if C1::try_from(first).is_err() {
            return Err(InvalidRString::DisallowedFirst(
                s.to_owned(),
                s.chars().next().unwrap_or('?'),
            ));
        }
        if let Some(pos) = iter.position(|&ch| C::try_from(ch).is_err()) {
            return Err(InvalidRString::InvalidChar(
                s.to_owned(),
                s.chars().nth(pos + 1).unwrap_or('?'),
                pos + 1,
            ));
        }
        if !s.is_ascii() {
            return Err(InvalidRString::NonAsciiChar);
        }
        Confined::<AsciiString, MIN, MAX>::check_len(bytes.len())?;
        Ok(())
    }

    /// Returns the number of ASCII characters in the string.
    #[inline]
    pub fn len(&self) -> usize {
        self.s.len()
    }

    /// Returns whether the string contains no characters.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.s.is_empty()
    }

    /// Returns the length as `u8` when `MAX <= u8::MAX`.
    #[inline]
    pub fn len_u8(&self) -> u8 {
        self.s.len_u8()
    }

    /// Returns the length as `u16` when `MAX <= u16::MAX`.
    #[inline]
    pub fn len_u16(&self) -> u16 {
        self.s.len_u16()
    }

    /// Returns the length as `u24` when `MAX <= U24MAX`.
    #[inline]
    pub fn len_u24(&self) -> u24 {
        self.s.len_u24()
    }

    /// Returns the length as `u32` when `MAX <= U32MAX`.
    #[inline]
    pub fn len_u32(&self) -> u32 {
        self.s.len_u32()
    }

    /// Returns the first character typed as `C1` when `MIN > 0`.
    #[inline]
    pub fn first(&self) -> C1 {
        let ch = *self.s.first();
        C1::try_from(ch.as_byte())
            .unwrap_or_else(|_| unreachable!("RString first character invariant broken"))
    }

    /// Returns a reference to the last [`AsciiChar`] when `MIN > 0`.
    #[inline]
    pub fn last(&self) -> &AsciiChar {
        self.s.last()
    }

    /// Widens the length bounds to `MIN2..=MAX2` (`MIN2 <= MIN` and `MAX <=
    /// MAX2`).
    #[inline]
    pub fn widen<const MIN2: usize, const MAX2: usize>(self) -> RString<C1, C, MIN2, MAX2> {
        RString {
            s: self.s.widen(),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Returns a reference to the inner [`Confined<AsciiString, MIN, MAX>`].
    #[inline]
    pub fn as_confined(&self) -> &Confined<AsciiString, MIN, MAX> {
        &self.s
    }

    /// Unwraps into the inner [`Confined<AsciiString, MIN, MAX>`].
    #[inline]
    pub fn into_confined(self) -> Confined<AsciiString, MIN, MAX> {
        self.s
    }

    /// Returns a reference to the underlying unconfined [`AsciiString`].
    #[inline]
    pub fn as_unconfined(&self) -> &AsciiString {
        self.s.as_unconfined()
    }

    /// Clones and returns the underlying unconfined [`AsciiString`].
    #[inline]
    pub fn to_unconfined(&self) -> AsciiString {
        self.s.to_unconfined()
    }

    /// Releases the underlying [`AsciiString`] from confinement.
    #[inline]
    pub fn release(self) -> AsciiString {
        self.s.release()
    }

    /// Appends a single character if it satisfies the character-set (`C1` when
    /// currently empty, `C` otherwise) and upper length bound `MAX`.
    pub fn push(&mut self, ch: char) -> Result<(), InvalidRString> {
        let Ok(byte) = u8::try_from(ch) else {
            let mut candidate = self.s.as_str().to_owned();
            candidate.push(ch);
            return if self.s.is_empty() {
                Err(InvalidRString::DisallowedFirst(candidate, ch))
            } else {
                Err(InvalidRString::InvalidChar(candidate, ch, self.s.len()))
            };
        };
        let Ok(ascii_ch) = AsciiChar::from_ascii(byte) else {
            let mut candidate = self.s.as_str().to_owned();
            candidate.push(ch);
            return if self.s.is_empty() {
                Err(InvalidRString::DisallowedFirst(candidate, ch))
            } else {
                Err(InvalidRString::InvalidChar(candidate, ch, self.s.len()))
            };
        };
        if self.s.is_empty() {
            if C1::try_from(byte).is_err() {
                return Err(InvalidRString::DisallowedFirst(format!("{ch}"), ch));
            }
        } else if C::try_from(byte).is_err() {
            let mut candidate = self.s.as_str().to_owned();
            candidate.push(ch);
            return Err(InvalidRString::InvalidChar(candidate, ch, self.s.len()));
        }
        self.s.push(ascii_ch)?;
        Ok(())
    }

    /// Removes and returns the character at `index`, checking index bounds,
    /// `MIN` length, and (when `index == 0` and a second character remains)
    /// that the new leading character satisfies `C1`.
    pub fn remove(&mut self, index: usize) -> Result<AsciiChar, InvalidRString> {
        self.s.check_boundary(index)?;
        self.s.check_undersize()?;
        if index == 0
            && let Some(&next) = self.s.as_bytes().get(1)
            && C1::try_from(next).is_err()
        {
            let tail = &self.s.as_str()[1..];
            return Err(InvalidRString::DisallowedFirst(
                tail.to_owned(),
                next as char,
            ));
        }
        Ok(self.s.remove(index)?)
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Default
    for RString<C1, C, MIN, MAX>
{
    fn default() -> Self {
        const {
            assert!(
                MIN <= MAX,
                "the lower bound of the confinement exceeds its upper bound"
            )
        };
        if MIN == 0 {
            return Self {
                s: Confined::from_checked(AsciiString::new()),
                first: PhantomData,
                rest: PhantomData,
            };
        }
        let mut bytes = Vec::with_capacity(MIN);
        bytes.push(C1::default().into());
        bytes.resize(MIN, C::default().into());
        Self::try_from(bytes)
            .expect("RestrictedCharSet::default() produced an invalid or non-ASCII byte")
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Deref
    for RString<C1, C, MIN, MAX>
{
    type Target = AsciiString;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.s.as_unconfined()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> AsRef<[u8]>
    for RString<C1, C, MIN, MAX>
{
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.s.as_bytes()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> AsRef<str>
    for RString<C1, C, MIN, MAX>
{
    #[inline]
    fn as_ref(&self) -> &str {
        self.s.as_str()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Borrow<str>
    for RString<C1, C, MIN, MAX>
{
    #[inline]
    fn borrow(&self) -> &str {
        self.s.as_str()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> FromStr
    for RString<C1, C, MIN, MAX>
{
    type Err = InvalidRString;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::check_str(s)?;
        let ascii = AsciiString::from_ascii(s.as_bytes())?;
        Ok(Self {
            s: Confined::from_checked(ascii),
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    From<&'static str> for RString<C1, C, MIN, MAX>
{
    /// Panics if the string contains invalid characters not matching
    /// [`RestrictedCharSet`] requirements or the string length is outside
    /// `MIN..=MAX`.
    fn from(s: &'static str) -> Self {
        Self::from_str(s).expect("invalid static string")
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    TryFrom<String> for RString<C1, C, MIN, MAX>
{
    type Error = InvalidRString;

    #[inline]
    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::check_str(&s)?;
        let ascii = AsciiString::from_ascii(s.into_bytes())?;
        Ok(Self {
            s: Confined::from_checked(ascii),
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    TryFrom<AsciiString> for RString<C1, C, MIN, MAX>
{
    type Error = InvalidRString;

    #[inline]
    fn try_from(ascii: AsciiString) -> Result<Self, InvalidRString> {
        Self::check_bytes(ascii.as_bytes())?;
        Ok(Self {
            s: Confined::from_checked(ascii),
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    TryFrom<Confined<AsciiString, MIN, MAX>> for RString<C1, C, MIN, MAX>
{
    type Error = InvalidRString;

    #[inline]
    fn try_from(confined: Confined<AsciiString, MIN, MAX>) -> Result<Self, InvalidRString> {
        Self::check_bytes(confined.as_bytes())?;
        Ok(Self {
            s: confined,
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    TryFrom<Vec<u8>> for RString<C1, C, MIN, MAX>
{
    type Error = InvalidRString;

    #[inline]
    fn try_from(vec: Vec<u8>) -> Result<Self, InvalidRString> {
        Self::check_bytes(&vec)?;
        let ascii = AsciiString::from_ascii(vec)?;
        Ok(Self {
            s: Confined::from_checked(ascii),
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> TryFrom<&[u8]>
    for RString<C1, C, MIN, MAX>
{
    type Error = InvalidRString;

    fn try_from(bytes: &[u8]) -> Result<Self, InvalidRString> {
        Self::check_bytes(bytes)?;
        let ascii = AsciiString::from_ascii(bytes)?;
        Ok(Self {
            s: Confined::from_checked(ascii),
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    From<RString<C1, C, MIN, MAX>> for String
{
    #[inline]
    fn from(s: RString<C1, C, MIN, MAX>) -> Self {
        s.s.release().into()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    From<RString<C1, C, MIN, MAX>> for AsciiString
{
    #[inline]
    fn from(s: RString<C1, C, MIN, MAX>) -> Self {
        s.s.release()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
    From<RString<C1, C, MIN, MAX>> for Confined<AsciiString, MIN, MAX>
{
    #[inline]
    fn from(s: RString<C1, C, MIN, MAX>) -> Self {
        s.s
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Debug
    for RString<C1, C, MIN, MAX>
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let c = short_type_name::<C>();
        let c1 = short_type_name::<C1>();
        let c = if c == c1 { c } else { format!("{c1}, {c}") };
        f.debug_tuple(&format!("RString<{c}[{MIN}..{MAX}]>"))
            .field(&self.as_str())
            .finish()
    }
}

impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Display
    for RString<C1, C, MIN, MAX>
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.s, f)
    }
}

#[cfg(feature = "serde")]
mod _serde {
    use alloc::string::String;

    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::*;

    impl<C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize> Serialize
        for RString<C1, C, MIN, MAX>
    {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            serializer.serialize_str(self.as_str())
        }
    }

    impl<'de, C1: RestrictedCharSet, C: RestrictedCharSet, const MIN: usize, const MAX: usize>
        Deserialize<'de> for RString<C1, C, MIN, MAX>
    {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let s = String::deserialize(deserializer)?;
            Self::try_from(s).map_err(D::Error::custom)
        }
    }
}
