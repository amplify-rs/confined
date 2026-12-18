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

//! Fixed-length [`Array`] wrapper and byte-array aliases (`src/array.rs`).

use core::borrow::{Borrow, BorrowMut};

use collections::ByteArray;
use confined::{
    Array, Bytes, Bytes4, Bytes16, Bytes20, Bytes32, Bytes32StrRev, Bytes64, FromSliceError,
};

mod construction {
    use super::*;

    #[test]
    fn with_fill_populates_every_slot() {
        let bytes = Bytes4::with_fill(0x5a);
        assert_eq!(bytes.as_array(), &[0x5a, 0x5a, 0x5a, 0x5a]);

        let words = Array::<u16, 3>::with_fill(0x1234);
        assert_eq!(words.as_array(), &[0x1234, 0x1234, 0x1234]);

        let empty = Array::<u8, 0>::with_fill(0xff);
        assert_eq!(empty.as_array(), &[0u8; 0]);
    }

    #[test]
    fn default_and_zero_initialize_all_elements() {
        assert!(Bytes4::default() == Bytes4::zero());
        assert_eq!(Bytes4::default().to_byte_array(), [0, 0, 0, 0]);
        assert_eq!(Array::<u32, 2>::default().into_array(), [0, 0]);
    }

    #[test]
    fn from_slice_and_checked_constructor_validate_length() {
        let checked = Bytes4::from_slice_checked([1, 2, 3, 4]);
        assert_eq!(checked.to_byte_array(), [1, 2, 3, 4]);
        assert!(Bytes4::from_slice([1, 2, 3, 4]) == Ok(checked));
        assert_eq!(
            Bytes4::from_slice([1, 2, 3]).map(Bytes4::into_array),
            Err(FromSliceError {
                actual: 3,
                expected: 4,
            })
        );
    }

    #[test]
    #[should_panic(expected = "slice length not matching type requirements")]
    fn from_slice_checked_panics_on_mismatched_length() {
        let _ = Bytes4::from_slice_checked([1, 2, 3]);
    }

    #[test]
    fn byte_aliases_preserve_configured_lengths() {
        assert_eq!(Bytes::<6>::zero().as_slice().len(), 6);
        assert_eq!(Bytes4::zero().as_slice().len(), 4);
        assert_eq!(Bytes16::zero().as_slice().len(), 16);
        assert_eq!(Bytes20::zero().as_slice().len(), 20);
        assert_eq!(Bytes32::zero().as_slice().len(), 32);
        assert_eq!(Bytes32StrRev::zero().as_slice().len(), 32);
        assert_eq!(Bytes64::zero().as_slice().len(), 64);

        let via_trait = <Bytes4 as ByteArray<4>>::from_byte_array([9, 8, 7, 6]);
        assert_eq!(<Bytes4 as ByteArray<4>>::to_byte_array(&via_trait), [
            9, 8, 7, 6
        ]);
        assert!(<Bytes4 as ByteArray<4>>::from_slice([9, 8, 7, 6]) == Ok(via_trait));
    }
}

mod access_and_iteration {
    use super::*;

    #[test]
    fn array_slice_and_borrow_views_reflect_in_place_mutations() {
        let mut arr = Bytes4::from_array([10, 20, 30, 40]);
        assert_eq!(arr.as_array(), &[10, 20, 30, 40]);

        arr.as_array_mut()[1] = 21;
        assert_eq!(arr.as_slice(), &[10, 21, 30, 40]);

        arr.as_slice_mut()[2] = 31;
        assert_eq!(<Bytes4 as AsRef<[u8]>>::as_ref(&arr), &[10, 21, 31, 40]);

        <Bytes4 as AsMut<[u8]>>::as_mut(&mut arr)[3] = 41;
        assert_eq!(<Bytes4 as Borrow<[u8]>>::borrow(&arr), &[10, 21, 31, 41]);

        <Bytes4 as BorrowMut<[u8]>>::borrow_mut(&mut arr)[0] = 11;
        assert_eq!(arr.into_array(), [11, 21, 31, 41]);
    }

    #[test]
    fn iterators_and_into_iter_traverse_elements_in_order() {
        let mut arr = Array::<u16, 4>::from_array([1, 2, 3, 4]);
        let mut sum = 0u16;
        for item in arr.iter() {
            sum += *item;
        }
        assert_eq!(sum, 10);

        for item in arr.iter_mut() {
            *item *= 2;
        }
        assert_eq!(arr.as_array(), &[2, 4, 6, 8]);

        let mut collected = [0u16; 4];
        for (idx, item) in arr.into_iter().enumerate() {
            collected[idx] = item;
        }
        assert_eq!(collected, [2, 4, 6, 8]);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_vec_clones_elements_in_order() {
        let arr = Bytes4::from_array([4, 5, 6, 7]);
        assert_eq!(arr.to_vec(), alloc::vec![4, 5, 6, 7]);
    }
}

#[cfg(feature = "alloc")]
extern crate alloc;

mod conversions {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct UnitElem(u8);

    impl From<UnitElem> for [UnitElem; 1] {
        fn from(elem: UnitElem) -> Self {
            [elem]
        }
    }

    #[test]
    fn raw_array_slice_and_into_array_conversions_roundtrip() {
        let arr: Bytes4 = <[u8; 4] as Into<Bytes4>>::into([5, 6, 7, 8]);
        let raw: [u8; 4] = arr.into();
        assert_eq!(raw, [5, 6, 7, 8]);

        assert!(Bytes4::try_from(&raw[..]) == Ok(arr));
        assert_eq!(
            Bytes4::try_from(&raw[..2]).map(Bytes4::into_array),
            Err(FromSliceError {
                actual: 2,
                expected: 4,
            })
        );

        let single = Array::<UnitElem, 1>::from(UnitElem(42));
        assert_eq!(single.into_array(), [UnitElem(42)]);
    }
}

mod indexing {
    use super::*;

    #[test]
    fn shared_and_mutable_index_ranges_match_underlying_array() {
        let mut arr = Array::<u8, 6>::from_array([10, 20, 30, 40, 50, 60]);

        assert_eq!(arr[0], 10);
        assert_eq!(&arr[1..4], &[20, 30, 40]);
        assert_eq!(&arr[..3], &[10, 20, 30]);
        assert_eq!(&arr[3..], &[40, 50, 60]);
        assert_eq!(&arr[1..=3], &[20, 30, 40]);
        assert_eq!(&arr[..=2], &[10, 20, 30]);
        assert_eq!(&arr[..], &[10, 20, 30, 40, 50, 60]);

        arr[0] = 11;
        assert_eq!(arr[0], 11);

        arr[1..3].copy_from_slice(&[21, 31]);
        assert_eq!(arr.as_array(), &[11, 21, 31, 40, 50, 60]);

        arr[..2].copy_from_slice(&[12, 22]);
        assert_eq!(arr.as_array(), &[12, 22, 31, 40, 50, 60]);

        arr[4..].copy_from_slice(&[51, 61]);
        assert_eq!(arr.as_array(), &[12, 22, 31, 40, 51, 61]);

        arr[2..=3].copy_from_slice(&[32, 42]);
        assert_eq!(arr.as_array(), &[12, 22, 32, 42, 51, 61]);

        arr[..=1].copy_from_slice(&[13, 23]);
        assert_eq!(arr.as_array(), &[13, 23, 32, 42, 51, 61]);

        arr[..].copy_from_slice(&[1, 2, 3, 4, 5, 6]);
        assert_eq!(arr.as_array(), &[1, 2, 3, 4, 5, 6]);
    }
}

mod bitwise {
    use super::*;

    #[test]
    fn bitwise_operators_and_assign_variants_transform_all_bytes() {
        let lhs = Bytes4::from_array([0b1111_0000, 0b1010_1010, 0x00, 0xff]);
        let rhs = Bytes4::from_array([0b1100_1100, 0b0101_1010, 0xff, 0x0f]);

        assert_eq!((lhs & rhs).to_byte_array(), [
            0b1100_0000,
            0b0000_1010,
            0x00,
            0x0f
        ]);
        assert_eq!((lhs | rhs).to_byte_array(), [
            0b1111_1100,
            0b1111_1010,
            0xff,
            0xff
        ]);
        assert_eq!((lhs ^ rhs).to_byte_array(), [
            0b0011_1100,
            0b1111_0000,
            0xff,
            0xf0
        ]);
        assert_eq!((!lhs).to_byte_array(), [
            0b0000_1111,
            0b0101_0101,
            0xff,
            0x00
        ]);

        let mut acc = lhs;
        acc &= rhs;
        assert!(acc == (lhs & rhs));

        let mut acc = lhs;
        acc |= rhs;
        assert!(acc == (lhs | rhs));

        let mut acc = lhs;
        acc ^= rhs;
        assert!(acc == (lhs ^ rhs));

        let rev_a = Array::<u8, 2, true>::from_array([0x0f, 0xf0]);
        let rev_b = Array::<u8, 2, true>::from_array([0xff, 0x00]);
        assert_eq!((!(rev_a ^ rev_b)).to_byte_array(), [0x0f, 0x0f]);
    }
}

#[cfg(feature = "rand")]
mod random {
    use super::*;

    #[test]
    fn random_generates_arrays_of_configured_length() {
        assert_eq!(Array::<u8, 0>::random().as_slice(), &[] as &[u8]);
        assert_eq!(Bytes32::random().as_slice().len(), 32);
        assert_eq!(Bytes32StrRev::random().as_slice().len(), 32);
    }
}

#[cfg(all(feature = "serde", feature = "hex", feature = "alloc"))]
mod serde_encoding {
    #[cfg(feature = "std")]
    use alloc::format;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;
    use core::fmt;

    use serde::de::{self, Deserializer, SeqAccess, Visitor};
    use serde::ser::{self, Impossible, SerializeTuple, Serializer};
    use serde::{Deserialize, Serialize};

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct BinError(String);

    impl fmt::Display for BinError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl core::error::Error for BinError {}

    impl ser::Error for BinError {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Self(msg.to_string())
        }
    }

    impl de::Error for BinError {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Self(msg.to_string())
        }
    }

    struct BinSerializer<'a> {
        out: &'a mut Vec<u8>,
        fail_at: Option<usize>,
    }

    struct BinTupleSerializer<'a> {
        out: &'a mut Vec<u8>,
        fail_at: Option<usize>,
    }

    impl<'a> SerializeTuple for BinTupleSerializer<'a> {
        type Ok = ();
        type Error = BinError;

        fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
        where
            T: ?Sized + Serialize,
        {
            if self.fail_at == Some(self.out.len()) {
                return Err(BinError(String::from("injected tuple element failure")));
            }
            value.serialize(&mut BinSerializer {
                out: self.out,
                fail_at: self.fail_at,
            })
        }

        fn end(self) -> Result<Self::Ok, Self::Error> {
            Ok(())
        }
    }

    macro_rules! unsupported_ser {
        ($($method:ident($ty:ty)),* $(,)?) => {
            $(
                fn $method(self, _: $ty) -> Result<Self::Ok, Self::Error> {
                    Err(BinError(String::from("unsupported")))
                }
            )*
        };
    }

    impl<'a> Serializer for &'a mut BinSerializer<'_> {
        type Ok = ();
        type Error = BinError;
        type SerializeSeq = Impossible<(), BinError>;
        type SerializeTuple = BinTupleSerializer<'a>;
        type SerializeTupleStruct = Impossible<(), BinError>;
        type SerializeTupleVariant = Impossible<(), BinError>;
        type SerializeMap = Impossible<(), BinError>;
        type SerializeStruct = Impossible<(), BinError>;
        type SerializeStructVariant = Impossible<(), BinError>;

        fn is_human_readable(&self) -> bool {
            false
        }

        fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
            self.out.push(v);
            Ok(())
        }

        fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
            if self.fail_at == Some(usize::MAX) {
                return Err(BinError(String::from("injected tuple start failure")));
            }
            Ok(BinTupleSerializer {
                out: self.out,
                fail_at: self.fail_at,
            })
        }

        unsupported_ser!(
            serialize_bool(bool),
            serialize_i8(i8),
            serialize_i16(i16),
            serialize_i32(i32),
            serialize_i64(i64),
            serialize_i128(i128),
            serialize_u16(u16),
            serialize_u32(u32),
            serialize_u64(u64),
            serialize_u128(u128),
            serialize_f32(f32),
            serialize_f64(f64),
            serialize_char(char),
            serialize_str(&str),
            serialize_bytes(&[u8]),
        );

        fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_unit_struct(self, _: &'static str) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_unit_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
        ) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _: &'static str,
            _: &T,
        ) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: &T,
        ) -> Result<Self::Ok, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_tuple_struct(
            self,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleStruct, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_tuple_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleVariant, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_struct(
            self,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeStruct, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }

        fn serialize_struct_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeStructVariant, Self::Error> {
            Err(BinError(String::from("unsupported")))
        }
    }

    struct BinDeserializer<'de> {
        bytes: &'de [u8],
        fail_at: Option<usize>,
    }

    struct ByteDeserializer(u8);

    impl<'de> Deserializer<'de> for ByteDeserializer {
        type Error = BinError;

        fn is_human_readable(&self) -> bool {
            false
        }

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            visitor.visit_u8(self.0)
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    struct BinSeqAccess<'de> {
        bytes: &'de [u8],
        idx: usize,
        fail_at: Option<usize>,
    }

    impl<'de> SeqAccess<'de> for BinSeqAccess<'de> {
        type Error = BinError;

        fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
        where
            T: de::DeserializeSeed<'de>,
        {
            if self.fail_at == Some(self.idx) {
                return Err(BinError(String::from("injected seq read failure")));
            }
            let Some(&byte) = self.bytes.get(self.idx) else {
                return Ok(None);
            };
            self.idx += 1;
            seed.deserialize(ByteDeserializer(byte)).map(Some)
        }
    }

    impl<'de> Deserializer<'de> for BinDeserializer<'de> {
        type Error = BinError;

        fn is_human_readable(&self) -> bool {
            false
        }

        fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
            Err(BinError(String::from("expected deserialize_tuple")))
        }

        fn deserialize_tuple<V: Visitor<'de>>(
            self,
            _len: usize,
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            visitor.visit_seq(BinSeqAccess {
                bytes: self.bytes,
                idx: 0,
                fail_at: self.fail_at,
            })
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq
            tuple_struct map struct enum identifier ignored_any
        }
    }

    #[test]
    fn binary_serde_roundtrips_raw_bytes_and_reports_short_or_failed_sequences() {
        let rev = Array::<u8, 4, true>::from_array([0x01, 0x02, 0x03, 0x04]);
        let mut encoded = Vec::new();
        rev.serialize(&mut BinSerializer {
            out: &mut encoded,
            fail_at: None,
        })
        .unwrap();
        assert_eq!(encoded, [0x01, 0x02, 0x03, 0x04]);

        let decoded = Array::<u8, 4, true>::deserialize(BinDeserializer {
            bytes: &encoded,
            fail_at: None,
        })
        .unwrap();
        assert_eq!(decoded, rev);

        let short_err = Bytes4::deserialize(BinDeserializer {
            bytes: &[0x01, 0x02],
            fail_at: None,
        })
        .unwrap_err();
        assert!(
            short_err.0.contains("an array of length 4"),
            "unexpected error message: {short_err}"
        );

        let elem_de_err = Bytes4::deserialize(BinDeserializer {
            bytes: &[0x01, 0x02, 0x03, 0x04],
            fail_at: Some(1),
        })
        .unwrap_err();
        assert_eq!(
            elem_de_err,
            BinError(String::from("injected seq read failure"))
        );

        let mut partial = Vec::new();
        let elem_ser_err = rev
            .serialize(&mut BinSerializer {
                out: &mut partial,
                fail_at: Some(2),
            })
            .unwrap_err();
        assert_eq!(
            elem_ser_err,
            BinError(String::from("injected tuple element failure"))
        );

        let mut untouched = Vec::new();
        let start_ser_err = rev
            .serialize(&mut BinSerializer {
                out: &mut untouched,
                fail_at: Some(usize::MAX),
            })
            .unwrap_err();
        assert_eq!(
            start_ser_err,
            BinError(String::from("injected tuple start failure"))
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn human_readable_serde_rejects_invalid_hex_strings() {
        let err = serde_json::from_str::<Bytes4>(r#""dead""#).unwrap_err();
        assert!(format!("{err}").contains("wrong hex data"));
    }
}
