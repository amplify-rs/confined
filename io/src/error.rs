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

use core::error::Error as CoreError;
use core::fmt;
#[cfg(feature = "std")]
use std::io;

#[cfg(not(feature = "alloc"))]
use amplify_io::StaticIoError;
use amplify_io::{ErrorKind, IoError};

/// Confinement bound violation encountered during confined stream I/O or
/// finalization.
///
/// Mirrors `confined::Error::Undersize` and `confined::Error::Oversize` for
/// streaming byte transfers, and converts into [`IoError`], `std::io::Error`
/// (with `ErrorKind::UnexpectedEof` and this error attached as the inner
/// payload under `std`), and (with the `confined` feature) `confined::Error`.
///
/// When converted into [`IoError`] with `alloc` enabled, the
/// [`ConfinedIoError`] payload is shared behind `Arc` along with an immutable
/// `(Display, Debug)` comparison key captured at conversion time.
/// [`Self::from_amplify_error`] recovers the payload across [`IoError`] clones;
/// under `std`, `from_io_error` recovers it from a direct or uniquely-unwrapped
/// `std::io::Error`.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ConfinedIoError {
    /// Stream reached EOF or was finalized before transferring the required
    /// minimum number of bytes.
    Undersize {
        /// Actual number of bytes transferred so far.
        count: usize,
        /// Minimum number of bytes required by the stream confinement.
        min: usize,
    },

    /// Operation attempted to transfer more bytes than permitted by the
    /// stream's maximum confinement bound.
    Oversize {
        /// Attempted total number of bytes.
        count: usize,
        /// Maximum number of bytes permitted by the stream confinement.
        max: usize,
    },
}

impl ConfinedIoError {
    /// Extracts a [`ConfinedIoError`] payload from a `std::io::Error` if the
    /// I/O error directly carries a confined stream bound violation.
    ///
    /// Note that converting a cloned [`IoError`] with other live clones into
    /// `std::io::Error` wraps the shared payload; convert back via
    /// [`IoError::from`] and use [`Self::from_amplify_error`] to inspect shared
    /// [`IoError`] clones.
    #[cfg(feature = "std")]
    #[inline]
    pub fn from_io_error(err: &io::Error) -> Option<Self> {
        err.get_ref()?.downcast_ref::<Self>().copied()
    }

    /// Extracts a [`ConfinedIoError`] payload from an [`IoError`], including
    /// cloned instances and round-tripped shared errors when `alloc` is
    /// enabled.
    #[inline]
    pub fn from_amplify_error(err: &IoError) -> Option<Self> {
        err.get_ref()?.downcast_ref::<Self>().copied()
    }
}

impl fmt::Display for ConfinedIoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undersize { count, min } => write!(
                f,
                "stream transfer of {count} bytes is less than lower confinement boundary of {min}"
            ),
            Self::Oversize { count, max } => write!(
                f,
                "stream transfer of {count} bytes exceeds upper confinement boundary of {max}"
            ),
        }
    }
}

impl CoreError for ConfinedIoError {}

#[cfg(feature = "confined")]
impl From<ConfinedIoError> for confined::Error {
    #[inline]
    fn from(err: ConfinedIoError) -> Self {
        match err {
            ConfinedIoError::Undersize { count, min } => Self::Undersize {
                len: count,
                min_len: min,
            },
            ConfinedIoError::Oversize { count, max } => Self::Oversize {
                len: count,
                max_len: max,
            },
        }
    }
}

#[cfg(feature = "std")]
impl From<ConfinedIoError> for io::Error {
    #[inline]
    fn from(err: ConfinedIoError) -> Self {
        io::Error::new(io::ErrorKind::UnexpectedEof, err)
    }
}

impl From<ConfinedIoError> for IoError {
    #[inline]
    fn from(err: ConfinedIoError) -> Self {
        #[cfg(feature = "alloc")]
        {
            IoError::new(ErrorKind::UnexpectedEof, err)
        }
        #[cfg(not(feature = "alloc"))]
        {
            static UNDERSIZE: StaticIoError = StaticIoError::new(
                ErrorKind::UnexpectedEof,
                "stream transfer is less than lower confinement boundary",
            );
            static OVERSIZE: StaticIoError = StaticIoError::new(
                ErrorKind::UnexpectedEof,
                "stream transfer exceeds upper confinement boundary",
            );
            match err {
                ConfinedIoError::Undersize { .. } => IoError::from_static(&UNDERSIZE),
                ConfinedIoError::Oversize { .. } => IoError::from_static(&OVERSIZE),
            }
        }
    }
}

/// Error returned when finalizing or releasing a confined stream whose bounds
/// are not satisfied, preserving ownership of the confined stream.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct UnfinishedIoError<S> {
    /// The confined stream that failed finalization.
    pub stream: S,
    /// The violated confinement bound.
    pub error: ConfinedIoError,
}

impl<S> UnfinishedIoError<S> {
    /// Consumes the error and returns the preserved confined stream.
    #[inline]
    pub fn into_stream(self) -> S {
        self.stream
    }

    /// Consumes the error and returns `(stream, error)`.
    #[inline]
    pub fn into_parts(self) -> (S, ConfinedIoError) {
        (self.stream, self.error)
    }
}

impl<S> fmt::Debug for UnfinishedIoError<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnfinishedIoError")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl<S> fmt::Display for UnfinishedIoError<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, f)
    }
}

impl<S> CoreError for UnfinishedIoError<S> {
    fn source(&self) -> Option<&(dyn CoreError + 'static)> {
        Some(&self.error)
    }
}

impl<S> From<UnfinishedIoError<S>> for ConfinedIoError {
    #[inline]
    fn from(err: UnfinishedIoError<S>) -> Self {
        err.error
    }
}

#[cfg(feature = "confined")]
impl<S> From<UnfinishedIoError<S>> for confined::Error {
    #[inline]
    fn from(err: UnfinishedIoError<S>) -> Self {
        err.error.into()
    }
}

#[cfg(feature = "std")]
impl<S> From<UnfinishedIoError<S>> for io::Error {
    #[inline]
    fn from(err: UnfinishedIoError<S>) -> Self {
        err.error.into()
    }
}

impl<S> From<UnfinishedIoError<S>> for IoError {
    #[inline]
    fn from(err: UnfinishedIoError<S>) -> Self {
        err.error.into()
    }
}
