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

use amplify_io::NullIo;

use super::{ConfinedIo, ConfinedReader, ConfinedWriter};
pub use crate::{ONE, U8MAX, U16MAX, U24MAX, U32MAX, U40MAX, U48MAX, U56MAX, U64MAX, ZERO};

/// [`ConfinedReader`] bounded to `0..=U8MAX` (`0..=255` bytes).
pub type TinyReader<R> = ConfinedReader<R, ZERO, U8MAX>;
/// [`ConfinedReader`] bounded to `0..=U16MAX` (`0..=65_535` bytes).
pub type SmallReader<R> = ConfinedReader<R, ZERO, U16MAX>;
/// [`ConfinedReader`] bounded to `0..=U24MAX` (`0..=16_777_215` bytes).
pub type MediumReader<R> = ConfinedReader<R, ZERO, U24MAX>;
/// [`ConfinedReader`] bounded to `0..=U32MAX` (`0..=4_294_967_295` bytes).
pub type LargeReader<R> = ConfinedReader<R, ZERO, U32MAX>;
/// [`ConfinedReader`] requiring at least `1` byte (`1..=MAX`).
pub type NonEmptyReader<R, const MAX: usize = U64MAX> = ConfinedReader<R, ONE, MAX>;

/// [`ConfinedWriter`] bounded to `0..=U8MAX` (`0..=255` bytes).
pub type TinyWriter<W = NullIo> = ConfinedWriter<W, ZERO, U8MAX>;
/// [`ConfinedWriter`] bounded to `0..=U16MAX` (`0..=65_535` bytes).
pub type SmallWriter<W = NullIo> = ConfinedWriter<W, ZERO, U16MAX>;
/// [`ConfinedWriter`] bounded to `0..=U24MAX` (`0..=16_777_215` bytes).
pub type MediumWriter<W = NullIo> = ConfinedWriter<W, ZERO, U24MAX>;
/// [`ConfinedWriter`] bounded to `0..=U32MAX` (`0..=4_294_967_295` bytes).
pub type LargeWriter<W = NullIo> = ConfinedWriter<W, ZERO, U32MAX>;
/// [`ConfinedWriter`] requiring at least `1` byte (`1..=MAX`).
pub type NonEmptyWriter<W = NullIo, const MAX: usize = U64MAX> = ConfinedWriter<W, ONE, MAX>;

/// [`ConfinedIo`] bounded to `0..=U8MAX` (`0..=255` bytes) in both directions.
pub type TinyIo<S = NullIo> = ConfinedIo<S, ZERO, U8MAX>;
/// [`ConfinedIo`] bounded to `0..=U16MAX` (`0..=65_535` bytes) in both
/// directions.
pub type SmallIo<S = NullIo> = ConfinedIo<S, ZERO, U16MAX>;
/// [`ConfinedIo`] bounded to `0..=U24MAX` (`0..=16_777_215` bytes) in both
/// directions.
pub type MediumIo<S = NullIo> = ConfinedIo<S, ZERO, U24MAX>;
/// [`ConfinedIo`] bounded to `0..=U32MAX` (`0..=4_294_967_295` bytes) in both
/// directions.
pub type LargeIo<S = NullIo> = ConfinedIo<S, ZERO, U32MAX>;
/// [`ConfinedIo`] requiring at least `1` byte (`1..=MAX`) in both directions.
pub type NonEmptyIo<S = NullIo, const MAX: usize = U64MAX> = ConfinedIo<S, ONE, MAX>;
