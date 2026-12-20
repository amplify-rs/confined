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

use core::hash::{BuildHasher, Hash};

use collections::heapless::binary_heap::{Kind, Max};
use collections::heapless::{
    BinaryHeap, Deque, IndexMap, IndexSet, LenType, LinearMap, String, Vec,
};
use collections::{CollectionBytes, CollectionCapacity, CollectionMap};

use crate::{Confined, Error, ItemLen, ONE, U8MAX, ZERO};

impl<T, const N: usize, L: LenType> ItemLen for Vec<T, N, L> {
    const MAX_CAPACITY: usize = N;

    fn try_push(&mut self, item: T) -> Result<(), T> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<const N: usize, L: LenType> ItemLen for String<N, L> {
    const MAX_ITEM_LEN: usize = char::MAX_LEN_UTF8;
    const MAX_CAPACITY: usize = N;

    fn confined_len(&self) -> usize {
        <Self as CollectionBytes>::byte_len(self)
    }

    fn item_len(item: &char) -> usize {
        <Self as CollectionBytes>::item_byte_len(item)
    }

    fn try_push(&mut self, item: char) -> Result<(), char> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<T, const N: usize> ItemLen for Deque<T, N> {
    const MAX_CAPACITY: usize = N;

    fn try_push(&mut self, item: T) -> Result<(), T> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<T: Ord, K: Kind, const N: usize> ItemLen for BinaryHeap<T, K, N> {
    const MAX_CAPACITY: usize = N;

    fn try_push(&mut self, item: T) -> Result<(), T> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<T: Eq + Hash, S: BuildHasher, const N: usize> ItemLen for IndexSet<T, S, N> {
    const MAX_CAPACITY: usize = N;

    fn item_growth(&self, item: &T) -> usize {
        usize::from(!self.contains(item))
    }
    fn try_push(&mut self, item: T) -> Result<(), T> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<K: Eq + Hash, V, S: BuildHasher, const N: usize> ItemLen for IndexMap<K, V, S, N> {
    const MAX_CAPACITY: usize = N;

    fn item_growth(&self, item: &(K, V)) -> usize {
        usize::from(!CollectionMap::contains_key(self, &item.0))
    }
    fn try_push(&mut self, item: (K, V)) -> Result<(), (K, V)> {
        CollectionCapacity::try_push(self, item)
    }

    fn prepare_entry(&mut self) -> Result<(), Error> {
        CollectionCapacity::try_reserve(self, 1)
            .map_err(|_| Error::CapacityExceeded { len: self.len() })
    }
}

impl<K: Eq, V, const N: usize> ItemLen for LinearMap<K, V, N> {
    const MAX_CAPACITY: usize = N;

    fn item_growth(&self, item: &(K, V)) -> usize {
        usize::from(!CollectionMap::contains_key(self, &item.0))
    }
    fn try_push(&mut self, item: (K, V)) -> Result<(), (K, V)> {
        CollectionCapacity::try_push(self, item)
    }
}

impl<T, const N: usize, L: LenType, const MIN: usize, const MAX: usize>
    Confined<Vec<T, N, L>, MIN, MAX>
{
    /// Removes an item while preserving the lower bound.
    pub fn remove(&mut self, index: usize) -> Result<T, Error> {
        self.check_boundary(index)?;
        self.check_undersize()?;
        Ok(self.0.remove(index))
    }
}

impl<T, const N: usize, L: LenType, const MAX: usize> Confined<Vec<T, N, L>, ZERO, MAX> {
    /// Removes the last item, or returns `None` if empty.
    ///
    /// ```
    /// # use confined::HeaplessVec;
    /// let mut vec = HeaplessVec::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(vec.pop(), Some(2));
    /// ```
    ///
    /// A vector with a lower bound has no such method, so the call fails to
    /// compile. Such a vector is shortened with `remove`, which checks the
    /// bound:
    ///
    /// ```compile_fail,E0596
    /// # use confined::NonEmptyHeaplessVec;
    /// let mut vec = NonEmptyHeaplessVec::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(vec.pop(), Some(2));
    /// ```
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }
}

impl<const N: usize, L: LenType, const MAX: usize> Confined<String<N, L>, ZERO, MAX> {
    /// Removes the last character, or returns `None` if empty.
    ///
    /// ```
    /// # use confined::HeaplessString;
    /// let mut string = HeaplessString::<4>::try_from_iter(['a', 'b']).unwrap();
    /// assert_eq!(string.pop(), Some('b'));
    /// ```
    ///
    /// A string with a lower bound has no such method, so the call fails to
    /// compile:
    ///
    /// ```compile_fail,E0596
    /// # use confined::NonEmptyHeaplessString;
    /// let mut string = NonEmptyHeaplessString::<4>::try_from_iter(['a', 'b']).unwrap();
    /// assert_eq!(string.pop(), Some('b'));
    /// ```
    pub fn pop(&mut self) -> Option<char> {
        self.0.pop()
    }
}

impl<T, const N: usize, const MIN: usize, const MAX: usize> Confined<Deque<T, N>, MIN, MAX> {
    /// Prepends an item, checking confinement and physical capacity.
    pub fn push_front(&mut self, item: T) -> Result<(), Error> {
        self.check_oversize()?;
        self.0
            .push_front(item)
            .map_err(|_| Error::CapacityExceeded { len: self.len() })
    }

    /// Appends an item, checking confinement and physical capacity.
    pub fn push_back(&mut self, item: T) -> Result<(), Error> {
        self.push(item)
    }
}

impl<T, const N: usize, const MAX: usize> Confined<Deque<T, N>, ZERO, MAX> {
    /// Removes the first item, or returns `None` if empty.
    ///
    /// ```
    /// # use confined::HeaplessDeque;
    /// let mut deque = HeaplessDeque::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(deque.pop_front(), Some(1));
    /// ```
    ///
    /// A deque with a lower bound has no such method, so the call fails to
    /// compile:
    ///
    /// ```compile_fail,E0596
    /// # use confined::NonEmptyHeaplessDeque;
    /// let mut deque = NonEmptyHeaplessDeque::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(deque.pop_front(), Some(1));
    /// ```
    pub fn pop_front(&mut self) -> Option<T> {
        self.0.pop_front()
    }

    /// Removes the last item, or returns `None` if empty.
    ///
    /// ```
    /// # use confined::HeaplessDeque;
    /// let mut deque = HeaplessDeque::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(deque.pop_back(), Some(2));
    /// ```
    ///
    /// A deque with a lower bound has no such method, so the call fails to
    /// compile:
    ///
    /// ```compile_fail,E0596
    /// # use confined::NonEmptyHeaplessDeque;
    /// let mut deque = NonEmptyHeaplessDeque::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(deque.pop_back(), Some(2));
    /// ```
    pub fn pop_back(&mut self) -> Option<T> {
        self.0.pop_back()
    }
}

impl<T: Ord, K: Kind, const N: usize, const MAX: usize> Confined<BinaryHeap<T, K, N>, ZERO, MAX> {
    /// Removes the highest-priority item, or returns `None` if empty.
    ///
    /// ```
    /// # use confined::HeaplessHeap;
    /// let mut heap = HeaplessHeap::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(heap.pop(), Some(2));
    /// ```
    ///
    /// A heap with a lower bound has no such method, so the call fails to
    /// compile:
    ///
    /// ```compile_fail,E0596
    /// # use confined::NonEmptyHeaplessHeap;
    /// let mut heap = NonEmptyHeaplessHeap::<u8, 3>::try_from_iter([1, 2]).unwrap();
    /// assert_eq!(heap.pop(), Some(2));
    /// ```
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }
}

impl<K: Eq + Hash, V, S: BuildHasher, const N: usize, const MIN: usize, const MAX: usize>
    Confined<IndexMap<K, V, S, N>, MIN, MAX>
{
    /// Removes a key while preserving the lower bound.
    pub fn remove(&mut self, key: &K) -> Result<Option<V>, Error> {
        self.remove_from_map(key, |map, key| map.swap_remove(key))
    }
}

impl<K: Eq, V, const N: usize, const MIN: usize, const MAX: usize>
    Confined<LinearMap<K, V, N>, MIN, MAX>
{
    /// Removes a key while preserving the lower bound.
    pub fn remove(&mut self, key: &K) -> Result<Option<V>, Error> {
        self.remove_from_map(key, |map, key| map.remove(key))
    }
}

impl<T: Eq + Hash, S: BuildHasher, const N: usize, const MIN: usize, const MAX: usize>
    Confined<IndexSet<T, S, N>, MIN, MAX>
{
    /// Removes an item while preserving the lower bound.
    pub fn remove(&mut self, item: &T) -> Result<bool, Error> {
        if !self.0.contains(item) {
            return Ok(false);
        }
        self.check_undersize()?;
        Ok(self.0.swap_remove(item))
    }
}

impl<T, const N: usize, L: LenType> From<Vec<T, N, L>> for Confined<Vec<T, N, L>, ZERO, N> {
    #[inline]
    fn from(col: Vec<T, N, L>) -> Self {
        Self(col)
    }
}

impl<const N: usize, L: LenType> From<String<N, L>> for Confined<String<N, L>, ZERO, N> {
    #[inline]
    fn from(col: String<N, L>) -> Self {
        Self(col)
    }
}

impl<T, const N: usize> From<Deque<T, N>> for Confined<Deque<T, N>, ZERO, N> {
    #[inline]
    fn from(col: Deque<T, N>) -> Self {
        Self(col)
    }
}

impl<T, K: Kind, const N: usize> From<BinaryHeap<T, K, N>>
    for Confined<BinaryHeap<T, K, N>, ZERO, N>
{
    #[inline]
    fn from(col: BinaryHeap<T, K, N>) -> Self {
        Self(col)
    }
}

impl<T, S, const N: usize> From<IndexSet<T, S, N>> for Confined<IndexSet<T, S, N>, ZERO, N> {
    #[inline]
    fn from(col: IndexSet<T, S, N>) -> Self {
        Self(col)
    }
}

impl<K, V, S, const N: usize> From<IndexMap<K, V, S, N>>
    for Confined<IndexMap<K, V, S, N>, ZERO, N>
{
    #[inline]
    fn from(col: IndexMap<K, V, S, N>) -> Self {
        Self(col)
    }
}

impl<K, V, const N: usize> From<LinearMap<K, V, N>> for Confined<LinearMap<K, V, N>, ZERO, N> {
    #[inline]
    fn from(col: LinearMap<K, V, N>) -> Self {
        Self(col)
    }
}

/// Deterministic 32-bit FNV [`BuildHasher`] used by default in
/// [`HeaplessIndexSet`] and [`HeaplessIndexMap`], matching
/// [`crate::heapless::index_set::FnvIndexSet`] and
/// [`crate::heapless::index_map::FnvIndexMap`].
pub type FnvBuildHasher = hash32::BuildHasherDefault<hash32::FnvHasher>;

/// A [`crate::heapless::Vec`] confined to `0..=MAX` items, backed by inline
/// storage of `MAX` items.
///
/// For separate inline capacity and confinement bounds (`MAX < CAP`), wrap
/// [`crate::heapless::Vec`] in [`Confined`] directly. Bounds exceeding `CAP`
/// fail to build:
///
/// ```compile_fail,E0080
/// # use confined::Confined;
/// # use confined::heapless::Vec;
/// let _ = Confined::<Vec<u8, 2>, 0, 4>::new();
/// ```
///
/// ```compile_fail,E0080
/// # use confined::Confined;
/// # use confined::heapless::Vec;
/// let _ = Confined::<Vec<u8, 0>, 0, 1>::with(7);
/// ```
pub type HeaplessVec<T, const MAX: usize, L = usize> = Confined<Vec<T, MAX, L>, ZERO, MAX>;

/// A non-empty [`crate::heapless::Vec`] confined to `1..=MAX` items, backed by
/// inline storage of `MAX` items.
pub type NonEmptyHeaplessVec<T, const MAX: usize, L = usize> = Confined<Vec<T, MAX, L>, ONE, MAX>;

/// A [`crate::heapless::Vec`] confined to `MIN..=MAX` items, backed by inline
/// storage of `MAX` items.
pub type ConfinedHeaplessVec<T, const MIN: usize, const MAX: usize, L = usize> =
    Confined<Vec<T, MAX, L>, MIN, MAX>;

/// A [`crate::heapless::Vec<u8, MAX, L>`] confined to `0..=MAX` bytes.
pub type HeaplessBlob<const MAX: usize, L = usize> = Confined<Vec<u8, MAX, L>, ZERO, MAX>;

/// A non-empty [`crate::heapless::Vec<u8, MAX, L>`] confined to `1..=MAX`
/// bytes.
pub type NonEmptyHeaplessBlob<const MAX: usize, L = usize> = Confined<Vec<u8, MAX, L>, ONE, MAX>;

/// A [`crate::heapless::Vec<u8, MAX, L>`] confined to `MIN..=MAX` bytes.
pub type ConfinedHeaplessBlob<const MIN: usize, const MAX: usize, L = usize> =
    Confined<Vec<u8, MAX, L>, MIN, MAX>;

/// A [`crate::heapless::String`] confined to `0..=MAX` UTF-8 bytes, backed by
/// inline storage of `MAX` bytes.
///
/// ```compile_fail,E0080
/// # use confined::Confined;
/// # use confined::heapless::String;
/// let _ = Confined::<String<2>, 0, 4>::with('€');
/// ```
pub type HeaplessString<const MAX: usize, L = usize> = Confined<String<MAX, L>, ZERO, MAX>;

/// A non-empty [`crate::heapless::String`] confined to `1..=MAX` UTF-8 bytes,
/// backed by inline storage of `MAX` bytes.
pub type NonEmptyHeaplessString<const MAX: usize, L = usize> = Confined<String<MAX, L>, ONE, MAX>;

/// A [`crate::heapless::String`] confined to `MIN..=MAX` UTF-8 bytes, backed by
/// inline storage of `MAX` bytes.
pub type ConfinedHeaplessString<const MIN: usize, const MAX: usize, L = usize> =
    Confined<String<MAX, L>, MIN, MAX>;

/// A [`crate::heapless::Deque`] confined to `0..=MAX` items, backed by inline
/// storage of `MAX` items.
pub type HeaplessDeque<T, const MAX: usize> = Confined<Deque<T, MAX>, ZERO, MAX>;

/// A non-empty [`crate::heapless::Deque`] confined to `1..=MAX` items, backed
/// by inline storage of `MAX` items.
pub type NonEmptyHeaplessDeque<T, const MAX: usize> = Confined<Deque<T, MAX>, ONE, MAX>;

/// A [`crate::heapless::Deque`] confined to `MIN..=MAX` items, backed by inline
/// storage of `MAX` items.
pub type ConfinedHeaplessDeque<T, const MIN: usize, const MAX: usize> =
    Confined<Deque<T, MAX>, MIN, MAX>;

/// A [`crate::heapless::BinaryHeap`] confined to `0..=MAX` items, defaulting to
/// a [`Max`] heap.
pub type HeaplessHeap<T, const MAX: usize, K = Max> = Confined<BinaryHeap<T, K, MAX>, ZERO, MAX>;

/// A non-empty [`crate::heapless::BinaryHeap`] confined to `1..=MAX` items,
/// defaulting to a [`Max`] heap.
pub type NonEmptyHeaplessHeap<T, const MAX: usize, K = Max> =
    Confined<BinaryHeap<T, K, MAX>, ONE, MAX>;

/// A [`crate::heapless::BinaryHeap`] confined to `MIN..=MAX` items, defaulting
/// to a [`Max`] heap.
pub type ConfinedHeaplessHeap<T, const MIN: usize, const MAX: usize, K = Max> =
    Confined<BinaryHeap<T, K, MAX>, MIN, MAX>;

/// A [`crate::heapless::LinearMap`] confined to `0..=MAX` entries, backed by
/// inline storage of `MAX` entries.
pub type HeaplessLinearMap<K, V, const MAX: usize> = Confined<LinearMap<K, V, MAX>, ZERO, MAX>;

/// A non-empty [`crate::heapless::LinearMap`] confined to `1..=MAX` entries,
/// backed by inline storage of `MAX` entries.
pub type NonEmptyHeaplessLinearMap<K, V, const MAX: usize> =
    Confined<LinearMap<K, V, MAX>, ONE, MAX>;

/// A [`crate::heapless::LinearMap`] confined to `MIN..=MAX` entries, backed by
/// inline storage of `MAX` entries.
pub type ConfinedHeaplessLinearMap<K, V, const MIN: usize, const MAX: usize> =
    Confined<LinearMap<K, V, MAX>, MIN, MAX>;

/// A [`crate::heapless::IndexSet`] confined to `0..=CAP` items (`CAP` must be a
/// power of two greater than `1`), defaulting to [`FnvBuildHasher`].
pub type HeaplessIndexSet<T, const CAP: usize, S = FnvBuildHasher> =
    Confined<IndexSet<T, S, CAP>, ZERO, CAP>;

/// A non-empty [`crate::heapless::IndexSet`] confined to `1..=CAP` items (`CAP`
/// must be a power of two greater than `1`), defaulting to [`FnvBuildHasher`].
pub type NonEmptyHeaplessIndexSet<T, const CAP: usize, S = FnvBuildHasher> =
    Confined<IndexSet<T, S, CAP>, ONE, CAP>;

/// A [`crate::heapless::IndexSet`] confined to `0..=255` (`U8MAX`) items backed
/// by a 256-slot table, supporting [`Confined::len_u8`].
pub type TinyHeaplessIndexSet<T, S = FnvBuildHasher> = Confined<IndexSet<T, S, 256>, ZERO, U8MAX>;

/// A [`crate::heapless::IndexMap`] confined to `0..=CAP` entries (`CAP` must be
/// a power of two greater than `1`), defaulting to [`FnvBuildHasher`].
pub type HeaplessIndexMap<K, V, const CAP: usize, S = FnvBuildHasher> =
    Confined<IndexMap<K, V, S, CAP>, ZERO, CAP>;

/// A non-empty [`crate::heapless::IndexMap`] confined to `1..=CAP` entries
/// (`CAP` must be a power of two greater than `1`), defaulting to
/// [`FnvBuildHasher`].
pub type NonEmptyHeaplessIndexMap<K, V, const CAP: usize, S = FnvBuildHasher> =
    Confined<IndexMap<K, V, S, CAP>, ONE, CAP>;

/// A [`crate::heapless::IndexMap`] confined to `0..=255` (`U8MAX`) entries
/// backed by a 256-slot table, supporting [`Confined::len_u8`].
pub type TinyHeaplessIndexMap<K, V, S = FnvBuildHasher> =
    Confined<IndexMap<K, V, S, 256>, ZERO, U8MAX>;
