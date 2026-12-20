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

//! Confined fixed-capacity collections of `heapless` (`src/fixed.rs` and
//! `src/imp/fixed_ascii.rs`).
//!
//! Fixed-capacity collections report their compile-time capacity via
//! [`ItemLen::MAX_CAPACITY`](confined::ItemLen::MAX_CAPACITY), so bounds with
//! `MAX_LEN > CAP` fail to build. Valid bounds (`MIN_LEN <= MAX_LEN <= CAP`)
//! report violations as [`Error::Oversize`] and [`Error::Undersize`] without
//! panicking. The storage of every collection below holds four items (eight
//! bytes for the string).
//!
//! Each module covers one collection or concern, and each test covers one case:
//! `vec`, `string`, `deque`, `heap`, `index_set`, `index_map`, `linear_map`,
//! `reservation`, `with`, `conversions` and `aliases`.

#![cfg(feature = "heapless")]

use std::hash::RandomState;

use confined::{Confined, Error, ItemLen, heapless as fixed};

mod vec {
    use super::*;

    type Bytes<const MIN: usize, const MAX: usize> = Confined<fixed::Vec<u8, 4>, MIN, MAX>;

    fn bytes_of<const MIN: usize, const MAX: usize>(items: &[u8]) -> Bytes<MIN, MAX> {
        Bytes::try_from_iter(items.iter().copied()).unwrap()
    }

    #[test]
    fn max_capacity_matches_inline_storage() {
        assert_eq!(<fixed::Vec<u8, 4> as ItemLen>::MAX_CAPACITY, 4);
    }

    #[test]
    fn push_adds_an_item_within_both_limits() {
        let mut bytes = bytes_of::<0, 3>(&[1, 2]);
        assert_eq!(bytes.push(3), Ok(()));
        assert_eq!(bytes.as_slice(), [1, 2, 3]);
    }

    #[test]
    fn push_is_refused_at_a_tighter_maximum() {
        let mut bytes = bytes_of::<0, 2>(&[1, 2]);
        assert_eq!(bytes.push(3), Err(Error::Oversize { len: 2, max_len: 2 }));
        assert_eq!(bytes.as_slice(), [1, 2]);
    }

    #[test]
    fn push_is_refused_when_full_storage_equals_maximum() {
        let mut bytes = bytes_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(bytes.push(5), Err(Error::Oversize { len: 4, max_len: 4 }));
        assert_eq!(bytes.as_slice(), [1, 2, 3, 4]);
    }

    #[test]
    fn extend_keeps_the_items_which_fit_the_storage() {
        let mut bytes = bytes_of::<0, 4>(&[1, 2]);
        assert_eq!(
            bytes.extend([3, 4, 5, 6]),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(bytes.as_slice(), [1, 2, 3, 4]);
    }

    #[test]
    fn construction_reports_oversize_at_full_storage() {
        assert_eq!(
            Bytes::<0, 4>::try_from_iter([1, 2, 3, 4, 5]),
            Err(Error::Oversize { len: 5, max_len: 4 })
        );
    }

    #[test]
    fn construction_reports_a_tighter_maximum_before_the_storage() {
        assert_eq!(
            Bytes::<0, 2>::try_from_iter([1, 2, 3, 4, 5]),
            Err(Error::Oversize { len: 3, max_len: 2 })
        );
    }

    #[test]
    fn widen_expands_bounds_up_to_inline_capacity() {
        let narrow = bytes_of::<1, 2>(&[1, 2]);
        let wide: Bytes<0, 4> = narrow.widen();
        assert_eq!(wide.len_u8(), 2);
        assert_eq!(wide.as_slice(), [1, 2]);
    }

    #[test]
    fn remove_returns_the_item_at_the_index() {
        let mut bytes = bytes_of::<1, 4>(&[1, 2, 3]);
        assert_eq!(bytes.remove(1), Ok(2));
        assert_eq!(bytes.as_slice(), [1, 3]);
    }

    #[test]
    fn remove_refuses_an_index_past_the_end() {
        let mut bytes = bytes_of::<1, 4>(&[1, 2, 3]);
        assert_eq!(
            bytes.remove(3),
            Err(Error::OutOfBoundary { index: 3, len: 3 })
        );
        assert_eq!(bytes.as_slice(), [1, 2, 3]);
    }

    #[test]
    fn remove_keeps_the_items_at_the_minimum() {
        let mut bytes = bytes_of::<2, 4>(&[1, 2]);
        assert_eq!(
            bytes.remove(0),
            Err(Error::Undersize { len: 2, min_len: 2 })
        );
        assert_eq!(bytes.as_slice(), [1, 2]);
    }

    #[test]
    fn pop_returns_the_last_item() {
        let mut bytes = bytes_of::<0, 4>(&[1, 2]);
        assert_eq!(bytes.pop(), Some(2));
        assert_eq!(bytes.as_slice(), [1]);
    }

    #[test]
    fn pop_of_an_empty_vector_returns_nothing() {
        let mut bytes = Bytes::<0, 4>::new();
        assert_eq!(bytes.pop(), None);
    }
}

mod string {
    use super::*;

    type Text<const MIN: usize, const MAX: usize> = Confined<fixed::String<8>, MIN, MAX>;

    fn text_of<const MIN: usize, const MAX: usize>(text: &str) -> Text<MIN, MAX> {
        Text::try_from_iter(text.chars()).unwrap()
    }

    #[test]
    fn length_is_measured_in_bytes() {
        let text = text_of::<0, 8>("a€");
        assert_eq!(text.len(), 4);
        assert_eq!(text.as_str(), "a€");
    }

    #[test]
    fn push_adds_a_character_within_both_limits() {
        let mut text = text_of::<0, 8>("ab");
        assert_eq!(text.push('€'), Ok(()));
        assert_eq!(text.as_str(), "ab€");
        assert_eq!(text.len(), 5);
    }

    #[test]
    fn push_counts_the_bytes_of_a_character_for_a_tighter_maximum() {
        // One more character, but three more bytes.
        let mut text = text_of::<0, 4>("ab");
        assert_eq!(text.push('€'), Err(Error::Oversize { len: 2, max_len: 4 }));
        assert_eq!(text.as_str(), "ab");
    }

    #[test]
    fn push_counts_the_bytes_of_a_character_at_full_capacity() {
        let mut text = text_of::<0, 8>("abcdef");
        assert_eq!(text.push('€'), Err(Error::Oversize { len: 6, max_len: 8 }));
        assert_eq!(text.as_str(), "abcdef");
    }

    #[test]
    fn push_fills_the_storage_exactly() {
        let mut text = text_of::<0, 8>("abcde");
        assert_eq!(text.push('€'), Ok(()));
        assert_eq!(text.len(), 8);
        assert_eq!(text.push('!'), Err(Error::Oversize { len: 8, max_len: 8 }));
    }

    #[test]
    fn construction_checks_the_minimum_in_bytes() {
        assert_eq!(
            Text::<4, 8>::try_from_iter("€".chars()),
            Err(Error::Undersize { len: 3, min_len: 4 })
        );
    }

    #[test]
    fn pop_returns_the_last_character() {
        let mut text = text_of::<0, 8>("a€");
        assert_eq!(text.pop(), Some('€'));
        assert_eq!(text.as_str(), "a");
        assert_eq!(text.len(), 1);
    }

    #[test]
    fn pop_of_an_empty_string_returns_nothing() {
        let mut text = Text::<0, 8>::new();
        assert_eq!(text.pop(), None);
    }
}

mod deque {
    use super::*;

    type Queue<const MIN: usize, const MAX: usize> = Confined<fixed::Deque<u8, 4>, MIN, MAX>;

    fn queue_of<const MIN: usize, const MAX: usize>(items: &[u8]) -> Queue<MIN, MAX> {
        Queue::try_from_iter(items.iter().copied()).unwrap()
    }

    fn items<const MIN: usize, const MAX: usize>(queue: &Queue<MIN, MAX>) -> Vec<u8> {
        queue.iter().copied().collect()
    }

    #[test]
    fn push_front_adds_the_first_item() {
        let mut queue = queue_of::<0, 3>(&[2, 3]);
        assert_eq!(queue.push_front(1), Ok(()));
        assert_eq!(items(&queue), [1, 2, 3]);
    }

    #[test]
    fn push_front_is_refused_at_a_tighter_maximum() {
        let mut queue = queue_of::<0, 2>(&[2, 3]);
        assert_eq!(
            queue.push_front(1),
            Err(Error::Oversize { len: 2, max_len: 2 })
        );
        assert_eq!(items(&queue), [2, 3]);
    }

    #[test]
    fn push_front_is_refused_at_full_capacity() {
        let mut queue = queue_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            queue.push_front(0),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(items(&queue), [1, 2, 3, 4]);
    }

    #[test]
    fn push_back_adds_the_last_item() {
        let mut queue = queue_of::<0, 3>(&[1, 2]);
        assert_eq!(queue.push_back(3), Ok(()));
        assert_eq!(items(&queue), [1, 2, 3]);
    }

    #[test]
    fn push_back_is_refused_at_a_tighter_maximum() {
        let mut queue = queue_of::<0, 2>(&[1, 2]);
        assert_eq!(
            queue.push_back(3),
            Err(Error::Oversize { len: 2, max_len: 2 })
        );
        assert_eq!(items(&queue), [1, 2]);
    }

    #[test]
    fn push_back_is_refused_at_full_capacity() {
        let mut queue = queue_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            queue.push_back(5),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(items(&queue), [1, 2, 3, 4]);
    }

    #[test]
    fn pop_front_returns_the_first_item() {
        let mut queue = queue_of::<0, 4>(&[1, 2]);
        assert_eq!(queue.pop_front(), Some(1));
        assert_eq!(items(&queue), [2]);
    }

    #[test]
    fn pop_back_returns_the_last_item() {
        let mut queue = queue_of::<0, 4>(&[1, 2]);
        assert_eq!(queue.pop_back(), Some(2));
        assert_eq!(items(&queue), [1]);
    }

    #[test]
    fn pops_of_an_empty_deque_return_nothing() {
        let mut queue = Queue::<0, 4>::new();
        assert_eq!(queue.pop_front(), None);
        assert_eq!(queue.pop_back(), None);
    }
}

mod heap {
    use fixed::binary_heap::{Max, Min};

    use super::*;

    type Heap<const MIN: usize, const MAX: usize> =
        Confined<fixed::BinaryHeap<u8, Max, 4>, MIN, MAX>;

    fn heap_of<const MIN: usize, const MAX: usize>(items: &[u8]) -> Heap<MIN, MAX> {
        Heap::try_from_iter(items.iter().copied()).unwrap()
    }

    #[test]
    fn push_adds_an_item_within_both_limits() {
        let mut heap = heap_of::<0, 3>(&[1, 3]);
        assert_eq!(heap.push(2), Ok(()));
        assert_eq!(heap.len(), 3);
        assert_eq!(heap.peek(), Some(&3));
    }

    #[test]
    fn push_is_refused_at_a_tighter_maximum() {
        let mut heap = heap_of::<0, 2>(&[1, 3]);
        assert_eq!(heap.push(2), Err(Error::Oversize { len: 2, max_len: 2 }));
        assert_eq!(heap.len(), 2);
    }

    #[test]
    fn push_is_refused_at_full_capacity() {
        let mut heap = heap_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(heap.push(5), Err(Error::Oversize { len: 4, max_len: 4 }));
        assert_eq!(heap.len(), 4);
        assert_eq!(heap.peek(), Some(&4));
    }

    #[test]
    fn pop_returns_the_greatest_item_of_a_max_heap() {
        let mut heap = heap_of::<0, 4>(&[1, 3, 2]);
        assert_eq!(heap.pop(), Some(3));
        assert_eq!(heap.pop(), Some(2));
        assert_eq!(heap.pop(), Some(1));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn pop_returns_the_least_item_of_a_min_heap() {
        let mut heap =
            Confined::<fixed::BinaryHeap<u8, Min, 4>, 0, 4>::try_from_iter([2, 1, 3]).unwrap();
        assert_eq!(heap.pop(), Some(1));
        assert_eq!(heap.pop(), Some(2));
        assert_eq!(heap.pop(), Some(3));
        assert_eq!(heap.pop(), None);
    }
}

mod index_set {
    use super::*;

    type Set<const MIN: usize, const MAX: usize> =
        Confined<fixed::IndexSet<u8, RandomState, 4>, MIN, MAX>;

    fn set_of<const MIN: usize, const MAX: usize>(items: &[u8]) -> Set<MIN, MAX> {
        Set::try_from_iter(items.iter().copied()).unwrap()
    }

    fn items<const MIN: usize, const MAX: usize>(set: &Set<MIN, MAX>) -> Vec<u8> {
        set.iter().copied().collect()
    }

    #[test]
    fn push_adds_a_new_item_within_both_limits() {
        let mut set = set_of::<0, 3>(&[1, 2]);
        assert_eq!(set.push(3), Ok(()));
        assert_eq!(items(&set), [1, 2, 3]);
    }

    #[test]
    fn push_refuses_a_new_item_at_a_tighter_maximum() {
        let mut set = set_of::<0, 2>(&[1, 2]);
        assert_eq!(set.push(3), Err(Error::Oversize { len: 2, max_len: 2 }));
        assert_eq!(items(&set), [1, 2]);
    }

    #[test]
    fn push_accepts_a_present_item_at_a_tighter_maximum() {
        let mut set = set_of::<0, 2>(&[1, 2]);
        assert_eq!(set.push(2), Ok(()));
        assert_eq!(items(&set), [1, 2]);
    }

    #[test]
    fn push_refuses_a_new_item_at_full_capacity() {
        let mut set = set_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(set.push(5), Err(Error::Oversize { len: 4, max_len: 4 }));
        assert_eq!(items(&set), [1, 2, 3, 4]);
    }

    #[test]
    fn push_accepts_a_present_item_at_full_capacity() {
        let mut set = set_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(set.push(4), Ok(()));
        assert_eq!(items(&set), [1, 2, 3, 4]);
    }

    #[test]
    fn remove_removes_a_present_item() {
        let mut set = set_of::<1, 4>(&[1, 2]);
        assert_eq!(set.remove(&2), Ok(true));
        assert_eq!(items(&set), [1]);
    }

    #[test]
    fn remove_of_an_absent_item_is_not_an_error_at_the_minimum() {
        let mut set = set_of::<2, 4>(&[1, 2]);
        assert_eq!(set.remove(&3), Ok(false));
        assert_eq!(items(&set), [1, 2]);
    }

    #[test]
    fn remove_keeps_a_present_item_at_the_minimum() {
        let mut set = set_of::<2, 4>(&[1, 2]);
        assert_eq!(set.remove(&2), Err(Error::Undersize { len: 2, min_len: 2 }));
        assert_eq!(items(&set), [1, 2]);
    }

    #[test]
    fn remove_moves_the_last_item_into_the_place_of_the_removed_one() {
        // Unlike `indexmap`, `heapless` removes by swapping, and has no
        // operation which keeps the order.
        let mut set = set_of::<1, 4>(&[1, 2, 3, 4]);
        assert_eq!(set.remove(&1), Ok(true));
        assert_eq!(items(&set), [4, 2, 3]);
        assert!(set.contains(&4) && set.contains(&2) && set.contains(&3));
    }
}

mod index_map {
    use super::*;

    type Map<const MIN: usize, const MAX: usize> =
        Confined<fixed::IndexMap<u8, char, RandomState, 4>, MIN, MAX>;

    fn map_of<const MIN: usize, const MAX: usize>(keys: &[u8]) -> Map<MIN, MAX> {
        Map::try_from_iter(keys.iter().map(|key| (*key, char::from(b'a' + key - 1)))).unwrap()
    }

    fn entries<const MIN: usize, const MAX: usize>(map: &Map<MIN, MAX>) -> Vec<(u8, char)> {
        map.iter().map(|(key, value)| (*key, *value)).collect()
    }

    #[test]
    fn insert_adds_a_new_key_within_both_limits() {
        let mut map = map_of::<0, 3>(&[1, 2]);
        assert_eq!(map.insert(3, 'c'), Ok(None));
        assert_eq!(entries(&map), [(1, 'a'), (2, 'b'), (3, 'c')]);
    }

    #[test]
    fn insert_replaces_the_value_of_an_existing_key_at_a_tighter_maximum() {
        let mut map = map_of::<0, 2>(&[1, 2]);
        assert_eq!(map.insert(2, 'x'), Ok(Some('b')));
        assert_eq!(entries(&map), [(1, 'a'), (2, 'x')]);
    }

    #[test]
    fn insert_refuses_a_new_key_at_a_tighter_maximum() {
        let mut map = map_of::<0, 2>(&[1, 2]);
        assert_eq!(
            map.insert(3, 'c'),
            Err(Error::Oversize { len: 2, max_len: 2 })
        );
        assert_eq!(entries(&map), [(1, 'a'), (2, 'b')]);
    }

    #[test]
    fn insert_refuses_a_new_key_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            map.insert(5, 'e'),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(map.len(), 4);
    }

    #[test]
    fn insert_replaces_the_value_of_an_existing_key_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(map.insert(4, 'x'), Ok(Some('d')));
        assert_eq!(map.get(&4), Some(&'x'));
    }

    #[test]
    fn push_refuses_a_new_key_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            map.push((5, 'e')),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(map.len(), 4);
    }

    #[test]
    fn vacant_entry_is_given_out_within_both_limits() {
        let mut map = map_of::<0, 3>(&[1, 2]);
        assert_eq!(*map.entry(3).unwrap().or_insert('c'), 'c');
        assert_eq!(entries(&map), [(1, 'a'), (2, 'b'), (3, 'c')]);
    }

    #[test]
    fn vacant_entry_is_refused_at_a_tighter_maximum() {
        let mut map = map_of::<0, 2>(&[1, 2]);
        assert_eq!(
            map.entry(3).err(),
            Some(Error::Oversize { len: 2, max_len: 2 })
        );
    }

    #[test]
    fn vacant_entry_is_refused_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            map.entry(5).err(),
            Some(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(map.len(), 4);
    }

    #[test]
    fn occupied_entry_is_given_out_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        *map.entry(4).unwrap().or_insert('x') = 'y';
        assert_eq!(map.get(&4), Some(&'y'));
    }

    #[test]
    fn remove_returns_the_value_of_a_present_key() {
        let mut map = map_of::<1, 4>(&[1, 2]);
        assert_eq!(map.remove(&2), Ok(Some('b')));
        assert_eq!(entries(&map), [(1, 'a')]);
    }

    #[test]
    fn remove_moves_the_last_entry_into_the_place_of_the_removed_one() {
        // Unlike `indexmap`, `heapless` removes by swapping, and has no
        // operation which keeps the order.
        let mut map = map_of::<1, 4>(&[1, 2, 3, 4]);
        assert_eq!(map.remove(&1), Ok(Some('a')));
        assert_eq!(entries(&map), [(4, 'd'), (2, 'b'), (3, 'c')]);
        assert_eq!(map.get(&4), Some(&'d'));
    }

    #[test]
    fn remove_of_an_absent_key_is_not_an_error_at_the_minimum() {
        let mut map = map_of::<2, 4>(&[1, 2]);
        assert_eq!(map.remove(&3), Ok(None));
        assert_eq!(entries(&map), [(1, 'a'), (2, 'b')]);
    }

    #[test]
    fn remove_keeps_a_present_key_at_the_minimum() {
        let mut map = map_of::<2, 4>(&[1, 2]);
        assert_eq!(map.remove(&2), Err(Error::Undersize { len: 2, min_len: 2 }));
        assert_eq!(entries(&map), [(1, 'a'), (2, 'b')]);
    }

    #[test]
    fn try_retain_stops_at_the_minimum() {
        let mut map = map_of::<2, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            map.try_retain(|_, _| false),
            Err(Error::Undersize { len: 0, min_len: 2 })
        );
        assert_eq!(entries(&map), [(3, 'c'), (4, 'd')]);
        assert_eq!(map.get(&3), Some(&'c'));
        assert_eq!(map.get(&1), None);
    }

    #[test]
    fn retain_removes_the_rejected_entries() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        map.retain(|key, _| key % 2 == 0);
        assert_eq!(entries(&map), [(2, 'b'), (4, 'd')]);
        assert_eq!(map.get(&4), Some(&'d'));
    }
}

mod linear_map {
    use super::*;

    type Map<const MIN: usize, const MAX: usize> =
        Confined<fixed::LinearMap<u8, char, 4>, MIN, MAX>;

    fn map_of<const MIN: usize, const MAX: usize>(keys: &[u8]) -> Map<MIN, MAX> {
        Map::try_from_iter(keys.iter().map(|key| (*key, char::from(b'a' + key - 1)))).unwrap()
    }

    #[test]
    fn insert_adds_a_new_key_within_both_limits() {
        let mut map = map_of::<0, 3>(&[1, 2]);
        assert_eq!(map.insert(3, 'c'), Ok(None));
        assert_eq!(map.get(&3), Some(&'c'));
        assert_eq!(map.len(), 3);
    }

    #[test]
    fn insert_replaces_the_value_of_an_existing_key_at_a_tighter_maximum() {
        let mut map = map_of::<0, 2>(&[1, 2]);
        assert_eq!(map.insert(2, 'x'), Ok(Some('b')));
        assert_eq!(map.get(&2), Some(&'x'));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn insert_refuses_a_new_key_at_a_tighter_maximum() {
        let mut map = map_of::<0, 2>(&[1, 2]);
        assert_eq!(
            map.insert(3, 'c'),
            Err(Error::Oversize { len: 2, max_len: 2 })
        );
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn insert_refuses_a_new_key_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(
            map.insert(5, 'e'),
            Err(Error::Oversize { len: 4, max_len: 4 })
        );
        assert_eq!(map.len(), 4);
    }

    #[test]
    fn insert_replaces_the_value_of_an_existing_key_at_full_capacity() {
        let mut map = map_of::<0, 4>(&[1, 2, 3, 4]);
        assert_eq!(map.insert(4, 'x'), Ok(Some('d')));
        assert_eq!(map.get(&4), Some(&'x'));
    }

    #[test]
    fn remove_returns_the_value_of_a_present_key() {
        let mut map = map_of::<1, 4>(&[1, 2]);
        assert_eq!(map.remove(&2), Ok(Some('b')));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn remove_of_an_absent_key_is_not_an_error_at_the_minimum() {
        let mut map = map_of::<2, 4>(&[1, 2]);
        assert_eq!(map.remove(&3), Ok(None));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn remove_keeps_a_present_key_at_the_minimum() {
        let mut map = map_of::<2, 4>(&[1, 2]);
        assert_eq!(map.remove(&2), Err(Error::Undersize { len: 2, min_len: 2 }));
        assert_eq!(map.len(), 2);
    }
}

mod reservation {
    use super::*;

    type Bytes<const MAX: usize> = Confined<fixed::Vec<u8, 4>, 0, MAX>;

    #[test]
    fn room_within_both_limits_is_available() {
        let mut bytes = Bytes::<4>::try_from_iter([1, 2]).unwrap();
        assert_eq!(bytes.try_reserve(2), Ok(()));
    }

    #[test]
    fn room_above_a_tighter_allowance_is_refused() {
        let mut bytes = Bytes::<3>::try_from_iter([1, 2]).unwrap();
        assert_eq!(
            bytes.try_reserve(2),
            Err(Error::Oversize { len: 2, max_len: 3 })
        );
    }

    #[test]
    fn room_above_full_capacity_is_refused_as_oversize() {
        let mut bytes = Bytes::<4>::try_from_iter([1, 2]).unwrap();
        assert_eq!(
            bytes.try_reserve(3),
            Err(Error::Oversize { len: 2, max_len: 4 })
        );
    }

    #[test]
    fn requested_capacity_is_capped_at_the_maximum() {
        assert!(Bytes::<2>::try_with_capacity(100).is_ok());
        assert!(Bytes::<4>::try_with_capacity(100).is_ok());
    }
}

mod with {
    use confined::{NonEmptyHeaplessIndexMap, NonEmptyHeaplessLinearMap, NonEmptyHeaplessVec};

    use super::*;

    #[test]
    fn single_item_is_stored() {
        let bytes = Confined::<fixed::Vec<u8, 4>, 1, 1>::with(7);
        assert_eq!(bytes.as_slice(), [7]);
        let alias = NonEmptyHeaplessVec::<u8, 4>::with(7);
        assert_eq!(alias.as_slice(), [7]);
    }

    #[test]
    fn single_character_is_stored() {
        let text = Confined::<fixed::String<8>, 1, 4>::with('€');
        assert_eq!(text.as_str(), "€");
    }

    #[test]
    fn single_key_value_is_stored_in_fixed_maps() {
        let linear = NonEmptyHeaplessLinearMap::<u8, char, 4>::with_key_value(1, 'a');
        assert_eq!(linear.get(&1), Some(&'a'));
        let indexed = NonEmptyHeaplessIndexMap::<u8, char, 4>::with_key_value(1, 'a');
        assert_eq!(indexed.get(&1), Some(&'a'));
    }
}

mod conversions {
    use confined::{
        AsciiGraphic, HeaplessAscii, HeaplessDeque, HeaplessHeap, HeaplessIndexMap,
        HeaplessIndexSet, HeaplessLinearMap, HeaplessString, HeaplessVec,
    };

    use super::*;

    #[test]
    fn unconfined_collections_convert_infallibly_when_bounds_match_capacity() {
        let mut raw_vec = fixed::Vec::<u8, 4>::new();
        raw_vec.push(7).unwrap();
        let vec = HeaplessVec::from(raw_vec);
        assert_eq!(vec.as_slice(), [7]);

        let mut raw_str = fixed::String::<8>::new();
        raw_str.push_str("a€").unwrap();
        let text = HeaplessString::from(raw_str);
        assert_eq!(text.as_str(), "a€");

        let raw_ascii =
            confined::ascii::HeaplessAscii::<8, AsciiGraphic>::try_from_str("c++").unwrap();
        let ascii = HeaplessAscii::from(raw_ascii);
        assert_eq!(ascii.as_str(), "c++");
        let roundtrip: confined::ascii::HeaplessAscii<8, AsciiGraphic> = ascii.into();
        assert_eq!(roundtrip.as_str(), "c++");

        let mut raw_deque = fixed::Deque::<u8, 4>::new();
        raw_deque.push_back(3).unwrap();
        let deque = HeaplessDeque::from(raw_deque);
        assert_eq!(deque.len(), 1);

        let mut raw_heap = fixed::BinaryHeap::<u8, fixed::binary_heap::Max, 4>::new();
        raw_heap.push(5).unwrap();
        let heap = HeaplessHeap::from(raw_heap);
        assert_eq!(heap.peek(), Some(&5));

        let mut raw_set = fixed::index_set::FnvIndexSet::<u8, 4>::new();
        raw_set.insert(9).unwrap();
        let set = HeaplessIndexSet::from(raw_set);
        assert!(set.contains(&9));

        let mut raw_map = fixed::index_map::FnvIndexMap::<u8, char, 4>::new();
        raw_map.insert(1, 'a').unwrap();
        let map = HeaplessIndexMap::from(raw_map);
        assert_eq!(map.get(&1), Some(&'a'));

        let mut raw_linear = fixed::LinearMap::<u8, char, 4>::new();
        raw_linear.insert(2, 'b').unwrap();
        let linear = HeaplessLinearMap::from(raw_linear);
        assert_eq!(linear.get(&2), Some(&'b'));
    }
}

mod aliases {
    use std::marker::PhantomData;

    use confined::{
        Alpha, AlphaNum, AsciiChar, ConfinedHeaplessAscii, ConfinedHeaplessBlob,
        ConfinedHeaplessDeque, ConfinedHeaplessHeap, ConfinedHeaplessLinearMap,
        ConfinedHeaplessString, ConfinedHeaplessVec, FnvBuildHasher, HeaplessAscii, HeaplessBlob,
        HeaplessDeque, HeaplessHeap, HeaplessIndexMap, HeaplessIndexSet, HeaplessLinearMap,
        HeaplessString, HeaplessVec, NonEmptyHeaplessAscii, NonEmptyHeaplessBlob,
        NonEmptyHeaplessDeque, NonEmptyHeaplessHeap, NonEmptyHeaplessIndexMap,
        NonEmptyHeaplessIndexSet, NonEmptyHeaplessLinearMap, NonEmptyHeaplessString,
        NonEmptyHeaplessVec, TinyHeaplessIndexMap, TinyHeaplessIndexSet, U8MAX,
    };
    use fixed::binary_heap::{Max, Min};

    use super::*;

    /// Builds only if both types are the same.
    fn same_type<T>(_: PhantomData<T>, _: PhantomData<T>) {}

    macro_rules! assert_alias {
        ($alias:ty = $target:ty) => {
            same_type(PhantomData::<$alias>, PhantomData::<$target>)
        };
    }

    #[test]
    fn vec_and_blob_aliases_bind_capacity_to_maximum() {
        assert_alias!(HeaplessVec<u16, 4> = Confined<fixed::Vec<u16, 4>, 0, 4>);
        assert_alias!(HeaplessVec<u16, 4, u8> = Confined<fixed::Vec<u16, 4, u8>, 0, 4>);
        assert_alias!(NonEmptyHeaplessVec<u16, 4> = Confined<fixed::Vec<u16, 4>, 1, 4>);
        assert_alias!(NonEmptyHeaplessVec<u16, 4, u8> = Confined<fixed::Vec<u16, 4, u8>, 1, 4>);
        assert_alias!(ConfinedHeaplessVec<u16, 2, 4> = Confined<fixed::Vec<u16, 4>, 2, 4>);
        assert_alias!(ConfinedHeaplessVec<u16, 2, 4, u8> = Confined<fixed::Vec<u16, 4, u8>, 2, 4>);

        assert_alias!(HeaplessBlob<16> = Confined<fixed::Vec<u8, 16>, 0, 16>);
        assert_alias!(HeaplessBlob<16, u8> = Confined<fixed::Vec<u8, 16, u8>, 0, 16>);
        assert_alias!(NonEmptyHeaplessBlob<16> = Confined<fixed::Vec<u8, 16>, 1, 16>);
        assert_alias!(NonEmptyHeaplessBlob<16, u8> = Confined<fixed::Vec<u8, 16, u8>, 1, 16>);
        assert_alias!(ConfinedHeaplessBlob<2, 16> = Confined<fixed::Vec<u8, 16>, 2, 16>);
        assert_alias!(ConfinedHeaplessBlob<2, 16, u8> = Confined<fixed::Vec<u8, 16, u8>, 2, 16>);
    }

    #[test]
    fn string_and_ascii_aliases_bind_capacity_to_maximum() {
        assert_alias!(HeaplessString<8> = Confined<fixed::String<8>, 0, 8>);
        assert_alias!(HeaplessString<8, u8> = Confined<fixed::String<8, u8>, 0, 8>);
        assert_alias!(NonEmptyHeaplessString<8> = Confined<fixed::String<8>, 1, 8>);
        assert_alias!(NonEmptyHeaplessString<8, u8> = Confined<fixed::String<8, u8>, 1, 8>);
        assert_alias!(ConfinedHeaplessString<2, 8> = Confined<fixed::String<8>, 2, 8>);
        assert_alias!(ConfinedHeaplessString<2, 8, u8> = Confined<fixed::String<8, u8>, 2, 8>);

        assert_alias!(
            HeaplessAscii<8> = Confined<confined::ascii::HeaplessAscii<8, AsciiChar, AsciiChar>, 0, 8>
        );
        assert_alias!(
            NonEmptyHeaplessAscii<8> =
                Confined<confined::ascii::HeaplessAscii<8, AsciiChar, AsciiChar>, 1, 8>
        );
        assert_alias!(
            ConfinedHeaplessAscii<2, 8> =
                Confined<confined::ascii::HeaplessAscii<8, AsciiChar, AsciiChar>, 2, 8>
        );
        assert_alias!(
            ConfinedHeaplessAscii<2, 8, Alpha, AlphaNum, u8> =
                Confined<confined::ascii::HeaplessAscii<8, Alpha, AlphaNum, u8>, 2, 8>
        );
    }

    #[test]
    fn deque_heap_and_linear_map_aliases_bind_capacity_to_maximum() {
        assert_alias!(HeaplessDeque<u8, 4> = Confined<fixed::Deque<u8, 4>, 0, 4>);
        assert_alias!(NonEmptyHeaplessDeque<u8, 4> = Confined<fixed::Deque<u8, 4>, 1, 4>);
        assert_alias!(ConfinedHeaplessDeque<u8, 2, 4> = Confined<fixed::Deque<u8, 4>, 2, 4>);

        assert_alias!(HeaplessHeap<u8, 4> = Confined<fixed::BinaryHeap<u8, Max, 4>, 0, 4>);
        assert_alias!(HeaplessHeap<u8, 4, Min> = Confined<fixed::BinaryHeap<u8, Min, 4>, 0, 4>);
        assert_alias!(NonEmptyHeaplessHeap<u8, 4> = Confined<fixed::BinaryHeap<u8, Max, 4>, 1, 4>);
        assert_alias!(
            ConfinedHeaplessHeap<u8, 2, 4, Min> = Confined<fixed::BinaryHeap<u8, Min, 4>, 2, 4>
        );

        assert_alias!(HeaplessLinearMap<u8, char, 4> = Confined<fixed::LinearMap<u8, char, 4>, 0, 4>);
        assert_alias!(
            NonEmptyHeaplessLinearMap<u8, char, 4> =
                Confined<fixed::LinearMap<u8, char, 4>, 1, 4>
        );
        assert_alias!(
            ConfinedHeaplessLinearMap<u8, char, 2, 4> =
                Confined<fixed::LinearMap<u8, char, 4>, 2, 4>
        );
    }

    #[test]
    fn index_aliases_default_to_fnv_and_support_tiny_u8_bounds() {
        assert_alias!(
            HeaplessIndexSet<u8, 4> = Confined<fixed::index_set::FnvIndexSet<u8, 4>, 0, 4>
        );
        assert_alias!(
            NonEmptyHeaplessIndexSet<u8, 4> =
                Confined<fixed::index_set::FnvIndexSet<u8, 4>, 1, 4>
        );
        assert_alias!(
            TinyHeaplessIndexSet<u8> =
                Confined<fixed::IndexSet<u8, FnvBuildHasher, 256>, 0, U8MAX>
        );
        assert_alias!(
            HeaplessIndexSet<u8, 4, RandomState> =
                Confined<fixed::IndexSet<u8, RandomState, 4>, 0, 4>
        );

        assert_alias!(
            HeaplessIndexMap<u8, char, 4> =
                Confined<fixed::index_map::FnvIndexMap<u8, char, 4>, 0, 4>
        );
        assert_alias!(
            NonEmptyHeaplessIndexMap<u8, char, 4> =
                Confined<fixed::index_map::FnvIndexMap<u8, char, 4>, 1, 4>
        );
        assert_alias!(
            TinyHeaplessIndexMap<u8, char> =
                Confined<fixed::IndexMap<u8, char, FnvBuildHasher, 256>, 0, U8MAX>
        );
        assert_alias!(
            HeaplessIndexMap<u8, char, 4, RandomState> =
                Confined<fixed::IndexMap<u8, char, RandomState, 4>, 0, 4>
        );
    }

    #[test]
    fn aliases_within_u8_support_len_u8() {
        let vec = HeaplessVec::<u8, 4>::try_from_iter([1, 2]).unwrap();
        assert_eq!(vec.len_u8(), 2);
        let blob = HeaplessBlob::<16>::try_from_iter([0xCA, 0xFE]).unwrap();
        assert_eq!(blob.len_u8(), 2);
        let text = HeaplessString::<8>::try_from_iter(['a', 'b']).unwrap();
        assert_eq!(text.len_u8(), 2);
        let ascii = HeaplessAscii::<8>::try_from_str("ok").unwrap();
        assert_eq!(ascii.len_u8(), 2);
        let set = TinyHeaplessIndexSet::<u8>::try_from_iter([1, 2, 3]).unwrap();
        assert_eq!(set.len_u8(), 3);
        let map = TinyHeaplessIndexMap::<u8, char>::try_from_iter([(1, 'a')]).unwrap();
        assert_eq!(map.len_u8(), 1);
    }
}
