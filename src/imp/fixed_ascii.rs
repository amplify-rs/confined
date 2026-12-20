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

#[cfg(feature = "alloc")]
use alloc::{borrow::Cow, boxed::Box, string::String};
use core::borrow::Borrow;
use core::str::FromStr;

use amplify_ascii::{
    AsciiChar, AsciiCharset, AsciiStr, HeaplessAscii as RawHeaplessAscii, HeaplessAsciiError,
};
use heapless::LenType;

use crate::base::sealed::{Confinement, ConfinementGrow};
use crate::{Confined, ConfinedAsciiError, Error, ONE, ZERO};

/// An inline [`crate::ascii::HeaplessAscii`] string confined to `0..=MAX`
/// bytes, backed by inline storage of `MAX` bytes. `C` restricts the first
/// character and `Rest` restricts all following characters.
///
/// For separate inline capacity and confinement bounds (`MAX < CAP`), wrap
/// [`crate::ascii::HeaplessAscii`] in [`Confined`] directly. Bounds exceeding
/// `CAP` fail to build:
///
/// ```compile_fail,E0080
/// # use confined::Confined;
/// # use confined::ascii::HeaplessAscii;
/// let _ = Confined::<HeaplessAscii<2>, 0, 4>::try_from_str("ab");
/// ```
pub type HeaplessAscii<const MAX: usize, C = AsciiChar, Rest = C, L = usize> =
    Confined<RawHeaplessAscii<MAX, C, Rest, L>, ZERO, MAX>;

/// A non-empty inline [`crate::ascii::HeaplessAscii`] string confined to
/// `1..=MAX` bytes, backed by inline storage of `MAX` bytes.
pub type NonEmptyHeaplessAscii<const MAX: usize, C = AsciiChar, Rest = C, L = usize> =
    Confined<RawHeaplessAscii<MAX, C, Rest, L>, ONE, MAX>;

/// An inline [`crate::ascii::HeaplessAscii`] string confined to `MIN..=MAX`
/// bytes, backed by inline storage of `MAX` bytes. `C` restricts the first
/// character and `Rest` restricts all following characters.
///
/// ```
/// use confined::{AsciiGraphic, ConfinedHeaplessAscii};
/// type Key = ConfinedHeaplessAscii<1, 8, AsciiGraphic>;
/// assert!(Key::try_from_str("c++").is_ok());
/// assert!(Key::try_from_str("a b").is_err());
/// assert!(Key::try_from_str("123456789").is_err());
/// ```
pub type ConfinedHeaplessAscii<
    const MIN: usize,
    const MAX: usize,
    C = AsciiChar,
    Rest = C,
    L = usize,
> = Confined<RawHeaplessAscii<MAX, C, Rest, L>, MIN, MAX>;

impl<const N: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Confinement
    for RawHeaplessAscii<N, C, R, L>
{
    const MAX_CAPACITY: usize = N;

    #[cfg(feature = "serde")]
    const SERDE_TRANSPARENT: bool = true;

    fn confined_len(&self) -> usize {
        self.len()
    }
    fn clear(&mut self) {
        self.clear();
    }
}

impl<const N: usize, C: AsciiCharset, L: LenType> ConfinementGrow<C>
    for RawHeaplessAscii<N, C, C, L>
{
    const MAX_ELEM_LEN: usize = 1;
    fn elem_growth(&self, _: &C) -> usize {
        1
    }
    fn try_push_elem(&mut self, elem: C) -> Result<(), C> {
        self.try_push(elem)
    }
}

impl From<HeaplessAsciiError> for ConfinedAsciiError {
    fn from(err: HeaplessAsciiError) -> Self {
        match err {
            HeaplessAsciiError::Ascii(e) => Self::Ascii(e),
            HeaplessAsciiError::Capacity { capacity, .. } => {
                Self::Confinement(Error::CapacityExceeded { len: capacity })
            }
        }
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    /// Checks the byte length and character sets before copying into inline
    /// storage.
    pub fn try_from_str(s: &str) -> Result<Self, ConfinedAsciiError> {
        Self::check_len(s.len())?;
        Ok(Self(RawHeaplessAscii::try_from_str(s)?))
    }

    /// Checks raw bytes without requiring a UTF-8 conversion first.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, ConfinedAsciiError> {
        Self::check_len(bytes.len())?;
        Ok(Self(RawHeaplessAscii::try_from_bytes(bytes)?))
    }

    /// Copies an already validated string after checking the length.
    pub fn try_from_ascii_str(s: AsciiStr<'_, C, R>) -> Result<Self, Error> {
        Self::check_len(s.len())?;
        Ok(Self(
            RawHeaplessAscii::try_from_ascii_str(s)
                .map_err(|_| Error::CapacityExceeded { len: N })?,
        ))
    }
}

impl<const N: usize, C: AsciiCharset, R: AsciiCharset, L: LenType>
    From<RawHeaplessAscii<N, C, R, L>> for Confined<RawHeaplessAscii<N, C, R, L>, ZERO, N>
{
    #[inline]
    fn from(value: RawHeaplessAscii<N, C, R, L>) -> Self {
        Self(value)
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> From<Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>> for RawHeaplessAscii<N, C, R, L>
{
    #[inline]
    fn from(value: Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>) -> Self {
        value.0
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> FromStr for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Err = ConfinedAsciiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from_str(s)
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<&str> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = ConfinedAsciiError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from_str(value)
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<&[u8]> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = ConfinedAsciiError;
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(value)
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<AsciiStr<'_, C, R>> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = Error;
    fn try_from(value: AsciiStr<'_, C, R>) -> Result<Self, Self::Error> {
        Self::try_from_ascii_str(value)
    }
}

#[cfg(feature = "alloc")]
impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<String> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = ConfinedAsciiError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from_str(&value)
    }
}

#[cfg(feature = "alloc")]
impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<Box<str>> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = ConfinedAsciiError;
    fn try_from(value: Box<str>) -> Result<Self, Self::Error> {
        Self::try_from_str(&value)
    }
}

#[cfg(feature = "alloc")]
impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> TryFrom<Cow<'_, str>> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    type Error = ConfinedAsciiError;
    fn try_from(value: Cow<'_, str>) -> Result<Self, Self::Error> {
        Self::try_from_str(&value)
    }
}

#[cfg(feature = "alloc")]
impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> From<Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>> for String
{
    fn from(value: Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>) -> Self {
        value.as_str().into()
    }
}

#[cfg(feature = "alloc")]
impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> From<Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>> for Box<str>
{
    fn from(value: Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>) -> Self {
        value.as_str().into()
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> PartialEq<str> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> PartialEq<&str> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> AsRef<str> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> AsRef<[u8]> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl<
    const N: usize,
    const MIN: usize,
    const MAX: usize,
    C: AsciiCharset,
    R: AsciiCharset,
    L: LenType,
> Borrow<str> for Confined<RawHeaplessAscii<N, C, R, L>, MIN, MAX>
{
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
