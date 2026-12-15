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

use std::io;
#[cfg(any(unix, target_os = "wasi"))]
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd};
#[cfg(windows)]
use std::os::windows::io::{AsRawSocket, AsSocket, BorrowedSocket, RawSocket};

use amplify_num::u24;

use super::error::{ConfinedIoError, UnfinishedIoError};
use crate::{U8MAX, U16MAX, U24MAX, U32MAX, ZERO};

/// Stream reader enforcing compile-time byte count confinement bounds
/// `MIN..=MAX`.
///
/// `ConfinedReader` guarantees at compile time that `MIN <= MAX`, caps every
/// bounded adapter read (including [`io::Read::read_to_end`] and
/// [`io::Read::read_to_string`]) to the remaining `MAX` allowance without ever
/// reading extra bytes past `MAX` from the inner reader, and reports
/// [`ConfinedIoError::Oversize`] (via [`io::ErrorKind::UnexpectedEof`]) when an
/// operation attempts to read past `MAX` or [`ConfinedIoError::Undersize`] if
/// the inner stream reaches EOF before `MIN` bytes have been transferred. To
/// consume a whole stream to EOF and reject trailing bytes past `MAX`, use
/// [`Self::read_to_eof`], [`Self::read_to_eof_string`], or (with the
/// `confined` feature) `read_confined` and `read_confined_string`.
///
/// Mutable access to the wrapped reader and [`io::Seek`] are intentionally
/// omitted so safe code cannot bypass the byte-transfer confinement invariants
/// through `&mut R`. Only bytes transferred through this adapter are counted
/// and bounded; reading directly via shared handles (such as `&File` or
/// `&TcpStream` obtained from [`Self::as_unconfined`], [`AsRef`], or OS
/// descriptor/socket traits) bypasses confinement accounting.
///
/// # Examples
///
/// ```
/// use std::io::{Cursor, Read};
///
/// use confined_io::{ConfinedIoError, ConfinedReader, TinyReader};
///
/// # #[cfg(feature = "confined")]
/// # {
/// let blob = ConfinedReader::<_, 2, 5>::read_confined(Cursor::new(b"abcd")).unwrap();
/// assert_eq!(blob.as_slice(), b"abcd");
/// # }
///
/// let mut reader = TinyReader::new(Cursor::new(b"hello"));
/// let mut buf = [0u8; 5];
/// reader.read_exact(&mut buf).unwrap();
/// assert_eq!(reader.count_u8(), 5);
/// let _cursor = reader.release();
///
/// let mut short = ConfinedReader::<_, 4, 8>::new(Cursor::new(b"ab"));
/// let err = short.read_to_end(&mut Vec::new()).unwrap_err();
/// assert_eq!(
///     ConfinedIoError::from_io_error(&err),
///     Some(ConfinedIoError::Undersize { count: 2, min: 4 })
/// );
/// ```
///
/// Inverted bounds (`MIN > MAX`) are rejected at build time:
///
/// ```compile_fail,E0080
/// use std::io::Cursor;
/// use confined_io::ConfinedReader;
///
/// let _ = ConfinedReader::<_, 5, 4>::new(Cursor::new(b"abcd"));
/// ```
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ConfinedReader<R, const MIN: usize, const MAX: usize> {
    pub(super) count: usize,
    pub(super) reader: R,
}

impl<R, const MIN: usize, const MAX: usize> ConfinedReader<R, MIN, MAX> {
    const ASSERT_BOUNDS: () = {
        assert!(
            MIN <= MAX,
            "the lower bound of the stream confinement exceeds its upper bound"
        );
    };

    /// Wraps `reader` in a confined stream bounded to `MIN..=MAX` bytes.
    ///
    /// Fails to compile if `MIN > MAX`.
    #[inline]
    pub const fn new(reader: R) -> Self {
        let () = Self::ASSERT_BOUNDS;
        Self { count: 0, reader }
    }

    #[inline]
    pub(super) const fn from_raw_parts(reader: R, count: usize) -> Self {
        let () = Self::ASSERT_BOUNDS;
        assert!(
            count <= MAX,
            "confined reader count exceeds upper confinement bound"
        );
        Self { count, reader }
    }

    /// Returns the number of bytes read through this confined stream so far.
    #[inline]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Returns the number of bytes read as [`u8`].
    ///
    /// Fails to compile unless `MAX <= U8MAX`.
    ///
    /// ```compile_fail,E0080
    /// use std::io::Cursor;
    /// use confined_io::SmallReader;
    ///
    /// let reader = SmallReader::new(Cursor::new(b"abc"));
    /// let _ = reader.count_u8();
    /// ```
    #[inline]
    pub const fn count_u8(&self) -> u8 {
        const {
            assert!(
                MAX <= U8MAX,
                "`count_u8` is allowed only on streams confined to at most `U8MAX` bytes"
            );
        };
        self.count as u8
    }

    /// Returns the number of bytes read as [`u16`].
    ///
    /// Fails to compile unless `MAX <= U16MAX`.
    #[inline]
    pub const fn count_u16(&self) -> u16 {
        #[allow(clippy::absurd_extreme_comparisons)]
        const {
            assert!(
                MAX <= U16MAX,
                "`count_u16` is allowed only on streams confined to at most `U16MAX` bytes"
            );
        };
        self.count as u16
    }

    /// Returns the number of bytes read as [`u24`].
    ///
    /// Fails to compile unless `MAX <= U24MAX`.
    #[inline]
    pub const fn count_u24(&self) -> u24 {
        #[allow(clippy::absurd_extreme_comparisons)]
        const {
            assert!(
                MAX <= U24MAX,
                "`count_u24` is allowed only on streams confined to at most `U24MAX` bytes"
            );
        };
        u24::with(self.count as u32)
    }

    /// Returns the number of bytes read as [`u32`].
    ///
    /// Fails to compile unless `MAX <= U32MAX`.
    #[inline]
    pub const fn count_u32(&self) -> u32 {
        #[allow(clippy::absurd_extreme_comparisons)]
        const {
            assert!(
                MAX <= U32MAX,
                "`count_u32` is allowed only on streams confined to at most `U32MAX` bytes"
            );
        };
        self.count as u32
    }

    /// Returns the lower confinement bound `MIN`.
    #[inline]
    pub const fn min_bound(&self) -> usize {
        MIN
    }

    /// Returns the upper confinement bound `MAX`.
    #[inline]
    pub const fn max_bound(&self) -> usize {
        MAX
    }

    /// Returns the maximum number of additional bytes that may still be read.
    #[inline]
    pub const fn remaining(&self) -> usize {
        MAX - self.count
    }

    /// Returns the minimum number of additional bytes still required to satisfy
    /// `MIN`.
    #[inline]
    pub const fn remaining_min(&self) -> usize {
        MIN.saturating_sub(self.count)
    }

    /// Returns `true` if at least `MIN` bytes have been read.
    #[inline]
    pub const fn is_satisfied(&self) -> bool {
        self.count >= MIN
    }

    /// Returns `true` if the upper limit `MAX` has been reached.
    #[inline]
    pub const fn is_exhausted(&self) -> bool {
        self.count == MAX
    }

    /// Validates that the transferred byte count currently satisfies
    /// `MIN..=MAX`.
    #[inline]
    pub const fn check(&self) -> Result<(), ConfinedIoError> {
        if self.count < MIN {
            return Err(ConfinedIoError::Undersize {
                count: self.count,
                min: MIN,
            });
        }
        Ok(())
    }

    /// Widens the confinement to looser bounds `MIN2..=MAX2` without runtime
    /// checks.
    ///
    /// Fails to compile unless `MIN2 <= MIN` and `MAX <= MAX2`.
    ///
    /// ```compile_fail,E0080
    /// use std::io::Cursor;
    /// use confined_io::ConfinedReader;
    ///
    /// let reader = ConfinedReader::<_, 1, 8>::new(Cursor::new(b"abcd"));
    /// let _: ConfinedReader<_, 2, 8> = reader.widen();
    /// ```
    #[inline]
    pub fn widen<const MIN2: usize, const MAX2: usize>(self) -> ConfinedReader<R, MIN2, MAX2> {
        const {
            assert!(
                MIN2 <= MIN && MAX <= MAX2,
                "the new bounds of the confinement do not include the current bounds"
            );
        };
        ConfinedReader {
            count: self.count,
            reader: self.reader,
        }
    }

    /// Returns a shared reference to the underlying unconfined reader.
    ///
    /// Reads performed directly on shared handles (such as `&File` or
    /// `&TcpStream`) bypass this adapter's byte counter and bounds.
    #[inline]
    pub const fn as_unconfined(&self) -> &R {
        &self.reader
    }

    /// Clones and returns an unconfined copy of the underlying reader.
    #[inline]
    pub fn to_unconfined(&self) -> R
    where
        R: Clone,
    {
        self.reader.clone()
    }

    /// Releases the underlying reader after verifying that at least `MIN` bytes
    /// were read, preserving `self` inside [`UnfinishedIoError`] otherwise.
    #[inline]
    pub fn try_release(self) -> Result<R, UnfinishedIoError<Self>> {
        if let Err(error) = self.check() {
            return Err(UnfinishedIoError {
                stream: self,
                error,
            });
        }
        Ok(self.reader)
    }

    /// Releases the underlying reader, panicking if fewer than `MIN` bytes were
    /// read.
    ///
    /// # Panics
    ///
    /// Panics if `self.count() < MIN`.
    #[inline]
    pub fn release_checked(self) -> R {
        self.try_release()
            .expect("stream confinement lower bound is not satisfied")
    }

    /// Unconditionally unwraps the underlying reader without checking whether
    /// `MIN` has been satisfied (useful when aborting a stream early).
    #[inline]
    pub fn into_unconfined(self) -> R {
        self.reader
    }
}

impl<R, const MAX: usize> ConfinedReader<R, ZERO, MAX> {
    /// Infallibly releases the underlying reader when `MIN == 0`.
    ///
    /// Streams with a non-zero lower bound (`MIN > 0`) do not provide this
    /// method; use [`Self::try_release`], [`Self::release_checked`], or
    /// [`Self::into_unconfined`] instead:
    ///
    /// ```compile_fail,E0599
    /// use std::io::Cursor;
    /// use confined_io::NonEmptyReader;
    ///
    /// let reader = NonEmptyReader::<_, 8>::new(Cursor::new(b"abcd"));
    /// let _ = reader.release();
    /// ```
    #[inline]
    pub fn release(self) -> R {
        self.reader
    }
}

impl<R: io::Read, const MIN: usize, const MAX: usize> ConfinedReader<R, MIN, MAX> {
    /// Consumes this reader to EOF while enforcing `MIN..=MAX`, appending the
    /// transferred bytes to `buf`.
    ///
    /// Unlike [`io::Read::read_to_end`] (which stops at `MAX` without reading
    /// past the confinement bound), verifying that the underlying stream has
    /// ended at `MAX` reads one additional probe byte from `R`. If `R`
    /// continues past `MAX`, that probe byte is consumed from `R` and
    /// [`ConfinedIoError::Oversize`] (wrapped in [`io::Error`]) is returned.
    ///
    /// `MAX` bounds transferred content length rather than raw memory
    /// allocation: `Vec::try_reserve` and the allocator may allocate spare
    /// capacity beyond `MAX`.
    pub fn read_to_eof(mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        let appended = io::Read::read_to_end(&mut self, buf)?;
        if self.count == MAX {
            let mut probe = [0u8; 1];
            let extra = read_retry_interrupted(&mut self.reader, &mut probe)?;
            if extra > probe.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "inner reader reported more bytes than requested buffer slice",
                ));
            }
            if extra > 0 {
                return Err(ConfinedIoError::Oversize {
                    count: MAX.saturating_add(extra),
                    max: MAX,
                }
                .into());
            }
        }
        Ok(appended)
    }

    /// Consumes this reader to EOF while enforcing `MIN..=MAX` byte bounds,
    /// appending valid UTF-8 text to `buf`.
    ///
    /// Valid UTF-8 read prior to an I/O error (including
    /// [`ConfinedIoError::Oversize`] when the stream continues past `MAX`) is
    /// appended to `buf` before the error is returned, whereas invalid UTF-8
    /// leaves `buf` unchanged. Verifying EOF at `MAX` reads one probe byte from
    /// `R` (see [`Self::read_to_eof`]).
    ///
    /// `MAX` bounds UTF-8 byte length rather than raw memory allocation:
    /// `Vec::try_reserve` and the allocator may allocate spare capacity beyond
    /// `MAX`.
    pub fn read_to_eof_string(self, buf: &mut String) -> io::Result<usize> {
        read_utf8_into(buf, |raw| self.read_to_eof(raw))
    }
}

#[cfg(feature = "confined")]
impl<R: io::Read, const MIN: usize, const MAX: usize> ConfinedReader<R, MIN, MAX> {
    /// Reads `reader` to EOF while enforcing `MIN..=MAX` on the resulting byte
    /// length, returning a [`confined::Confined`] byte vector.
    ///
    /// `MAX` bounds content length rather than raw memory allocation:
    /// `Vec::try_reserve` and the allocator may allocate spare capacity beyond
    /// `MAX`, so callers must not treat this method as a hard memory-allocation
    /// ceiling. Verifying EOF at `MAX` reads one probe byte from `reader`
    /// (consumed if `reader` is a borrowed handle that continues past `MAX`).
    pub fn read_confined(reader: R) -> io::Result<confined::Confined<Vec<u8>, MIN, MAX>> {
        let mut bytes = Vec::new();
        Self::new(reader).read_to_eof(&mut bytes)?;
        Ok(confined::Confined::try_from(bytes)
            .expect("ConfinedReader::read_to_eof verified MIN..=MAX bounds"))
    }

    /// Reads UTF-8 text from `reader` to EOF while enforcing `MIN..=MAX` on the
    /// resulting byte length, returning a [`confined::Confined`] [`String`].
    ///
    /// `MAX` bounds UTF-8 byte length rather than raw memory allocation:
    /// `Vec::try_reserve` and the allocator may allocate spare capacity beyond
    /// `MAX`, so callers must not treat this method as a hard memory-allocation
    /// ceiling. Verifying EOF at `MAX` reads one probe byte from `reader`
    /// (consumed if `reader` is a borrowed handle that continues past `MAX`).
    pub fn read_confined_string(reader: R) -> io::Result<confined::Confined<String, MIN, MAX>> {
        let mut text = String::new();
        Self::new(reader).read_to_eof_string(&mut text)?;
        Ok(confined::Confined::try_from(text)
            .expect("ConfinedReader::read_to_eof_string verified MIN..=MAX byte bounds"))
    }
}

impl<R, const MIN: usize, const MAX: usize> From<R> for ConfinedReader<R, MIN, MAX> {
    #[inline]
    fn from(reader: R) -> Self {
        Self::new(reader)
    }
}

impl<R: Default, const MIN: usize, const MAX: usize> Default for ConfinedReader<R, MIN, MAX> {
    #[inline]
    fn default() -> Self {
        Self::new(R::default())
    }
}

impl<R, const MIN: usize, const MAX: usize> AsRef<R> for ConfinedReader<R, MIN, MAX> {
    #[inline]
    fn as_ref(&self) -> &R {
        &self.reader
    }
}

pub(super) fn fill_buf_confined<R: io::BufRead, const MIN: usize, const MAX: usize>(
    reader: &mut R,
    count: usize,
) -> io::Result<&[u8]> {
    let remaining = MAX - count;
    if remaining == 0 {
        return Err(ConfinedIoError::Oversize {
            count: MAX.saturating_add(1),
            max: MAX,
        }
        .into());
    }
    let buf = reader.fill_buf()?;
    if buf.is_empty() && count < MIN {
        return Err(ConfinedIoError::Undersize { count, min: MIN }.into());
    }
    Ok(&buf[..buf.len().min(remaining)])
}

const VECTORED_BATCH_SIZE: usize = 64;

fn read_retry_interrupted<R: io::Read>(reader: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match reader.read(buf) {
            Ok(n) => return Ok(n),
            Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

struct RestoreStringGuard<'a> {
    dst: &'a mut String,
    raw: Option<Vec<u8>>,
    prefix_len: usize,
}

impl Drop for RestoreStringGuard<'_> {
    fn drop(&mut self) {
        if let Some(mut raw) = self.raw.take() {
            raw.truncate(self.prefix_len);
            *self.dst = String::from_utf8(raw).expect("original String prefix is valid UTF-8");
        }
    }
}

fn read_utf8_into<F>(buf: &mut String, read_fn: F) -> io::Result<usize>
where
    F: FnOnce(&mut Vec<u8>) -> io::Result<usize>,
{
    let prefix_len = buf.len();
    let raw = core::mem::take(buf).into_bytes();
    let mut guard = RestoreStringGuard {
        dst: buf,
        raw: Some(raw),
        prefix_len,
    };
    let res = read_fn(guard.raw.as_mut().expect("guard owns buffer"));
    let appended_utf8 =
        core::str::from_utf8(&guard.raw.as_ref().expect("guard owns buffer")[prefix_len..]);
    match appended_utf8 {
        Ok(_) => {
            let full = guard.raw.take().expect("guard owns buffer");
            *guard.dst =
                String::from_utf8(full).expect("prefix and appended slice are valid UTF-8");
            res
        }
        Err(err) => res.and_then(|_| Err(io::Error::new(io::ErrorKind::InvalidData, err))),
    }
}

impl<R: io::Read, const MIN: usize, const MAX: usize> io::Read for ConfinedReader<R, MIN, MAX> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let remaining = MAX - self.count;
        if remaining == 0 {
            return Err(ConfinedIoError::Oversize {
                count: MAX.saturating_add(1),
                max: MAX,
            }
            .into());
        }
        let allowed = buf.len().min(remaining);
        let read = self.reader.read(&mut buf[..allowed])?;
        if read > allowed {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "inner reader reported more bytes than requested buffer slice",
            ));
        }
        if read == 0 && self.count < MIN {
            return Err(ConfinedIoError::Undersize {
                count: self.count,
                min: MIN,
            }
            .into());
        }
        self.count += read;
        Ok(read)
    }

    fn read_vectored(&mut self, bufs: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        let Some(first_idx) = bufs.iter().position(|s| !s.is_empty()) else {
            return Ok(0);
        };
        let remaining = MAX - self.count;
        if remaining == 0 {
            return Err(ConfinedIoError::Oversize {
                count: MAX.saturating_add(1),
                max: MAX,
            }
            .into());
        }
        let end = first_idx + (bufs.len() - first_idx).min(VECTORED_BATCH_SIZE);
        let batch = &mut bufs[first_idx..end];
        if let Some(total) = batch
            .iter()
            .map(|s| s.len())
            .try_fold(0usize, usize::checked_add)
            && total <= remaining
        {
            let read = self.reader.read_vectored(batch)?;
            if read > total {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "inner reader reported more bytes than vectored buffer capacity",
                ));
            }
            if read == 0 && self.count < MIN {
                return Err(ConfinedIoError::Undersize {
                    count: self.count,
                    min: MIN,
                }
                .into());
            }
            self.count += read;
            return Ok(read);
        }
        self.read(&mut batch[0])
    }

    fn read_exact(&mut self, mut buf: &mut [u8]) -> io::Result<()> {
        if buf.len() > MAX - self.count {
            return Err(ConfinedIoError::Oversize {
                count: self.count.saturating_add(buf.len()),
                max: MAX,
            }
            .into());
        }
        while !buf.is_empty() {
            match self.read(buf) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "failed to fill whole buffer",
                    ));
                }
                Ok(n) => buf = &mut buf[n..],
                Err(ref e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        let mut appended = 0usize;
        let mut chunk = [0u8; 4096];
        while self.count < MAX {
            let mut allowed = (MAX - self.count).min(chunk.len());
            if buf.try_reserve(allowed).is_err() {
                buf.try_reserve(1)?;
                allowed = allowed.min(buf.capacity() - buf.len());
            }
            let read = read_retry_interrupted(&mut self.reader, &mut chunk[..allowed])?;
            if read > allowed {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "inner reader reported more bytes than requested buffer slice",
                ));
            }
            if read == 0 {
                if self.count < MIN {
                    return Err(ConfinedIoError::Undersize {
                        count: self.count,
                        min: MIN,
                    }
                    .into());
                }
                return Ok(appended);
            }
            self.count += read;
            buf.extend_from_slice(&chunk[..read]);
            appended += read;
        }
        Ok(appended)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        read_utf8_into(buf, |raw| self.read_to_end(raw))
    }
}

impl<R: io::BufRead, const MIN: usize, const MAX: usize> io::BufRead
    for ConfinedReader<R, MIN, MAX>
{
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        fill_buf_confined::<R, MIN, MAX>(&mut self.reader, self.count)
    }

    fn consume(&mut self, amt: usize) {
        let amt = amt.min(MAX - self.count);
        self.count += amt;
        self.reader.consume(amt);
    }
}

#[cfg(any(unix, target_os = "wasi"))]
impl<R: AsFd, const MIN: usize, const MAX: usize> AsFd for ConfinedReader<R, MIN, MAX> {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.reader.as_fd()
    }
}

#[cfg(any(unix, target_os = "wasi"))]
impl<R: AsRawFd, const MIN: usize, const MAX: usize> AsRawFd for ConfinedReader<R, MIN, MAX> {
    fn as_raw_fd(&self) -> RawFd {
        self.reader.as_raw_fd()
    }
}

#[cfg(windows)]
impl<R: AsSocket, const MIN: usize, const MAX: usize> AsSocket for ConfinedReader<R, MIN, MAX> {
    fn as_socket(&self) -> BorrowedSocket<'_> {
        self.reader.as_socket()
    }
}

#[cfg(windows)]
impl<R: AsRawSocket, const MIN: usize, const MAX: usize> AsRawSocket
    for ConfinedReader<R, MIN, MAX>
{
    fn as_raw_socket(&self) -> RawSocket {
        self.reader.as_raw_socket()
    }
}
