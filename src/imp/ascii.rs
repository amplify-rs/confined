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

use alloc::string::String;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::fmt::{self, Display, Formatter};
use core::str::FromStr;

use amplify_ascii::{
    AsciiChar, AsciiCharset, AsciiError, AsciiStr, AsciiString, FromAsciiError, InvalidAsciiChar,
};

use crate::{Confined, Error, ZERO};

/// Errors generated when constructing or mutating a [`Confined<AsciiString<C,
/// Rest>, MIN, MAX>`].
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum ConfinedAsciiError {
    /// Input or mutation violated ASCII or [`AsciiCharset`] invariants.
    Ascii(AsciiError),

    /// Confinement length, capacity, or index bounds were violated.
    Confinement(Error),
}

impl From<AsciiError> for ConfinedAsciiError {
    #[inline]
    fn from(err: AsciiError) -> Self {
        Self::Ascii(err)
    }
}

impl<S> From<FromAsciiError<S>> for ConfinedAsciiError {
    #[inline]
    fn from(err: FromAsciiError<S>) -> Self {
        Self::Ascii(err.ascii_error())
    }
}

impl From<Error> for ConfinedAsciiError {
    #[inline]
    fn from(err: Error) -> Self {
        Self::Confinement(err)
    }
}

impl Display for ConfinedAsciiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ascii(e) => Display::fmt(e, f),
            Self::Confinement(e) => Display::fmt(e, f),
        }
    }
}

impl core::error::Error for ConfinedAsciiError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Ascii(e) => Some(e),
            Self::Confinement(e) => Some(e),
        }
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[doc(hidden)]
    #[inline]
    pub fn __from_astr<const LEN: usize>(s: AsciiStr<'_, C, Rest>) -> Self {
        const {
            assert!(
                MIN_LEN <= MAX_LEN,
                "the lower bound of the confinement exceeds its upper bound"
            );
            assert!(
                LEN >= MIN_LEN,
                "ASCII string literal is shorter than confinement minimum length"
            );
            assert!(
                LEN <= MAX_LEN,
                "ASCII string literal exceeds confinement maximum length"
            );
        };
        Self::from_checked(AsciiString::from(s))
    }

    /// Validates `s` against `MIN_LEN..=MAX_LEN` and `<C, Rest>` before
    /// allocating.
    pub fn try_from_str(s: &str) -> Result<Self, ConfinedAsciiError> {
        Self::check_len(s.len())?;
        let valid = AsciiStr::<C, Rest>::try_from_str(s)?;
        Ok(Self::try_from_ascii_str(valid)?)
    }

    /// Validates `bytes` against `MIN_LEN..=MAX_LEN` and `<C, Rest>` before
    /// allocating.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, ConfinedAsciiError> {
        Self::check_len(bytes.len())?;
        let valid = AsciiStr::<C, Rest>::try_from_bytes(bytes)?;
        Ok(Self::try_from_ascii_str(valid)?)
    }

    /// Fallibly copies a validated [`AsciiStr<'_, C, Rest>`] into a confined
    /// [`AsciiString`].
    pub fn try_from_ascii_str(s: AsciiStr<'_, C, Rest>) -> Result<Self, Error> {
        Self::check_len(s.len())?;
        let mut out = String::new();
        out.try_reserve_exact(s.len())
            .map_err(|_| Error::CapacityExceeded { len: 0 })?;
        out.push_str(s.as_str());
        let ascii = AsciiString::from_string(out).unwrap_or_else(|_| unreachable!());
        Ok(Self(ascii))
    }

    /// Widens the character-set parameters to unrestricted [`AsciiChar`] while
    /// preserving `MIN_LEN..=MAX_LEN` without reallocating.
    #[inline]
    pub fn into_ascii(self) -> Confined<AsciiString<AsciiChar, AsciiChar>, MIN_LEN, MAX_LEN> {
        Confined(self.0.into_ascii())
    }

    /// Returns the first character typed as `C` when `MIN_LEN > 0`.
    ///
    /// ```
    /// # use confined::Confined;
    /// # use confined::ascii::{AsciiChar, AsciiString};
    /// let text: Confined<AsciiString, 1, 4> = "abc".parse().unwrap();
    /// assert_eq!(text.first(), AsciiChar::a);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// # use confined::Confined;
    /// # use confined::ascii::AsciiString;
    /// let text = Confined::<AsciiString, 0, 4>::new();
    /// let _ = text.first();
    /// ```
    #[inline]
    pub fn first(&self) -> C {
        const { assert!(MIN_LEN > 0, "the confinement may be empty") };
        self.0.first().expect("confinement broken")
    }

    /// Replaces the first character in place without reallocating when `MIN_LEN
    /// > 0`, returning the previous first character.
    #[inline]
    pub fn set_first(&mut self, ch: C) -> C {
        const { assert!(MIN_LEN > 0, "the confinement may be empty") };
        self.0.set_first(ch).expect("confinement broken")
    }

    /// Returns the last character as an unrestricted [`AsciiChar`] when
    /// `MIN_LEN > 0`.
    #[inline]
    pub fn last_ascii(&self) -> AsciiChar {
        const { assert!(MIN_LEN > 0, "the confinement may be empty") };
        self.0
            .get_ascii(self.len() - 1)
            .expect("confinement broken")
    }

    /// Appends `ch` if `self.len() < MAX_LEN` and `ch` satisfies `C` (when
    /// empty) or `Rest` (when non-empty).
    pub fn try_push(&mut self, ch: char) -> Result<(), ConfinedAsciiError> {
        self.check_oversize()?;
        let pos = self.len();
        if pos == 0 {
            C::try_from(ch).map_err(|cause| AsciiError { pos: 0, cause })?;
        } else {
            Rest::try_from(ch).map_err(|cause| AsciiError { pos, cause })?;
        }
        self.try_reserve(1)?;
        self.0.try_push(ch).unwrap_or_else(|_| unreachable!());
        Ok(())
    }

    /// Appends `s` if the resulting length fits `MAX_LEN` and `s` satisfies
    /// `<C, Rest>`.
    pub fn try_push_str(&mut self, s: &str) -> Result<(), ConfinedAsciiError> {
        let len = self.len();
        let Some(new_len) = len.checked_add(s.len()) else {
            return Err(Error::Oversize {
                len,
                max_len: MAX_LEN,
            }
            .into());
        };
        if new_len > MAX_LEN {
            return Err(Error::Oversize {
                len,
                max_len: MAX_LEN,
            }
            .into());
        }
        if s.is_empty() {
            return Ok(());
        }
        if len == 0 {
            AsciiStr::<C, Rest>::try_from_str(s)?;
        } else {
            AsciiStr::<Rest, Rest>::try_from_str(s)?;
        }
        self.try_reserve(s.len())?;
        self.0.try_push_str(s)?;
        Ok(())
    }

    /// Inserts `ch` at `index` if `index <= self.len()`, `self.len() <
    /// MAX_LEN`, and the resulting string satisfies `<C, Rest>`.
    pub fn try_insert(&mut self, index: usize, ch: char) -> Result<(), ConfinedAsciiError> {
        let len = self.len();
        if index > len {
            return Err(Error::OutOfBoundary { index, len }.into());
        }
        self.check_oversize()?;
        if index == 0 {
            C::try_from(ch).map_err(|cause| AsciiError { pos: 0, cause })?;
            if let Some(&old_first) = self.0.as_bytes().first()
                && !Rest::contains(old_first)
            {
                let displaced = AsciiChar::from_byte(old_first).unwrap_or_else(|_| unreachable!());
                return Err(AsciiError {
                    pos: 1,
                    cause: InvalidAsciiChar::Disallowed {
                        ch: displaced,
                        charset: Rest::CHARSET_NAME,
                    },
                }
                .into());
            }
        } else {
            Rest::try_from(ch).map_err(|cause| AsciiError { pos: index, cause })?;
        }
        self.try_reserve(1)?;
        self.0.try_insert(index, ch)?;
        Ok(())
    }

    /// Removes and returns the character at `index` as [`AsciiChar`], checking
    /// index bounds, `MIN_LEN`, and (when `index == 0`) that the new leading
    /// character satisfies `C`.
    pub fn try_remove(&mut self, index: usize) -> Result<AsciiChar, ConfinedAsciiError> {
        self.check_boundary(index)?;
        self.check_undersize()?;
        Ok(self.0.try_remove(index)?)
    }

    /// Removes and returns the last character as [`AsciiChar`] if doing so
    /// keeps `len >= MIN_LEN`.
    pub fn try_pop(&mut self) -> Result<AsciiChar, Error> {
        self.check_undersize()?;
        Ok(self.0.pop_ascii().expect("confinement broken"))
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MAX_LEN: usize>
    Confined<AsciiString<C, Rest>, ZERO, MAX_LEN>
{
    /// Removes and returns the last character as [`AsciiChar`], or `None` if
    /// empty (`MIN_LEN == 0`).
    #[inline]
    pub fn pop_ascii(&mut self) -> Option<AsciiChar> {
        self.0.pop_ascii()
    }
}

impl<C: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    Confined<AsciiString<C, C>, MIN_LEN, MAX_LEN>
{
    /// Returns the last character typed as `C` when `MIN_LEN > 0`.
    ///
    /// ```
    /// # use confined::Confined;
    /// # use confined::ascii::{AsciiChar, AsciiString};
    /// let text: Confined<AsciiString, 1, 4> = "abc".parse().unwrap();
    /// assert_eq!(text.last(), AsciiChar::c);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// # use confined::Confined;
    /// # use confined::ascii::AsciiString;
    /// let text = Confined::<AsciiString, 0, 4>::new();
    /// let _ = text.last();
    /// ```
    #[inline]
    pub fn last(&self) -> C {
        const { assert!(MIN_LEN > 0, "the confinement may be empty") };
        self.0.last().expect("confinement broken")
    }

    /// Replaces the last character in place without reallocating when `MIN_LEN
    /// > 0`, returning the previous last character.
    #[inline]
    pub fn set_last(&mut self, ch: C) -> C {
        const { assert!(MIN_LEN > 0, "the confinement may be empty") };
        let last = self.len() - 1;
        self.0.set(last, ch)
    }

    /// Replaces the character at `index` in place without reallocating,
    /// returning the previous character.
    #[inline]
    pub fn set(&mut self, index: usize, ch: C) -> Result<C, Error> {
        self.check_boundary(index)?;
        Ok(self.0.set(index, ch))
    }

    /// Inserts `ch` at `index` if `index <= self.len()` and `self.len() <
    /// MAX_LEN`.
    pub fn insert(&mut self, index: usize, ch: C) -> Result<(), Error> {
        let len = self.len();
        if index > len {
            return Err(Error::OutOfBoundary { index, len });
        }
        self.check_oversize()?;
        self.try_reserve(1)?;
        self.0.insert(index, ch);
        Ok(())
    }

    /// Removes and returns the character at `index` typed as `C`, unless doing
    /// so would violate index bounds or `MIN_LEN`.
    pub fn remove(&mut self, index: usize) -> Result<C, Error> {
        self.check_boundary(index)?;
        self.check_undersize()?;
        Ok(self.0.remove(index))
    }
}

impl<C: AsciiCharset, const MAX_LEN: usize> Confined<AsciiString<C, C>, ZERO, MAX_LEN> {
    /// Removes the last character from a homogeneous ASCII string and returns
    /// it, or [`None`] if it is empty (`MIN_LEN == 0`).
    ///
    /// ```
    /// # use confined::Confined;
    /// # use confined::ascii::{AsciiChar, AsciiString};
    /// let mut string: Confined<AsciiString, 0, 3> = "ab".parse().unwrap();
    /// assert_eq!(string.pop(), Some(AsciiChar::b));
    /// ```
    ///
    /// A string with a lower bound has no such method, so the call fails to
    /// compile:
    ///
    /// ```compile_fail,E0596
    /// # use confined::Confined;
    /// # use confined::ascii::{AsciiChar, AsciiString};
    /// let mut string: Confined<AsciiString, 1, 3> = "ab".parse().unwrap();
    /// assert_eq!(string.pop(), Some(AsciiChar::b));
    /// ```
    #[inline]
    pub fn pop(&mut self) -> Option<C> {
        self.0.pop()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> AsRef<str>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> AsRef<[u8]>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> Borrow<str>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn borrow(&self) -> &str {
        self.0.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> FromStr
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Err = ConfinedAsciiError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from_str(s)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> TryFrom<&str>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Error = ConfinedAsciiError;

    #[inline]
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from_str(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> TryFrom<&[u8]>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Error = ConfinedAsciiError;

    #[inline]
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    TryFrom<String> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Error = ConfinedAsciiError;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::check_len(value.len())?;
        let ascii = AsciiString::<C, Rest>::from_string(value)?;
        Ok(Self(ascii))
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    TryFrom<Vec<u8>> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Error = ConfinedAsciiError;

    #[inline]
    fn try_from(value: Vec<u8>) -> Result<Self, Self::Error> {
        Self::check_len(value.len())?;
        let ascii = AsciiString::<C, Rest>::from_utf8(value)?;
        Ok(Self(ascii))
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    TryFrom<AsciiStr<'_, C, Rest>> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    type Error = Error;

    #[inline]
    fn try_from(value: AsciiStr<'_, C, Rest>) -> Result<Self, Self::Error> {
        Self::try_from_ascii_str(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    From<Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>> for AsciiString<C, Rest>
{
    #[inline]
    fn from(value: Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>) -> Self {
        value.0
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    From<Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>> for String
{
    #[inline]
    fn from(value: Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>) -> Self {
        value.0.into_string()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    From<Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>> for Vec<u8>
{
    #[inline]
    fn from(value: Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>) -> Self {
        value.0.into_bytes()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize> PartialEq<str>
    for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    PartialEq<&str> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    PartialEq<String> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.0 == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    PartialEq<AsciiStr<'_, C, Rest>> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn eq(&self, other: &AsciiStr<'_, C, Rest>) -> bool {
        self.0 == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
    PartialEq<AsciiString<C, Rest>> for Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
{
    #[inline]
    fn eq(&self, other: &AsciiString<C, Rest>) -> bool {
        self.0 == *other
    }
}

#[cfg(feature = "std")]
mod io {
    use alloc::vec::Vec;
    use std::io;

    use amplify_ascii::{AsciiCharset, AsciiString};

    use crate::Confined;

    impl<C: AsciiCharset, Rest: AsciiCharset, const MIN_LEN: usize, const MAX_LEN: usize>
        Confined<AsciiString<C, Rest>, MIN_LEN, MAX_LEN>
    {
        /// Reads ASCII text from `reader` to EOF while enforcing
        /// `MIN_LEN..=MAX_LEN` and `<C, Rest>` on the resulting string.
        pub fn try_from_read(reader: impl io::Read) -> io::Result<Self> {
            let bytes = Confined::<Vec<u8>, MIN_LEN, MAX_LEN>::try_from_read(reader)?;
            let ascii = AsciiString::<C, Rest>::from_utf8(bytes.release())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.ascii_error()))?;
            Ok(Self(ascii))
        }
    }
}
