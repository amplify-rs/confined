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

#![cfg_attr(not(feature = "std"), no_std)]

#[test]
fn core_confined_reader_writer_and_io_work_without_alloc() {
    use core::error::Error as CoreError;

    use amplify_io::traits::{BufRead, Read, Write};
    use amplify_io::{ErrorKind, IoError, NullIo};
    use confined_io::{
        ConfinedIo, ConfinedIoError, ConfinedReader, ConfinedWriter, TinyReader, UnfinishedIoError,
    };

    fn assert_core_error<E: CoreError>() {}
    assert_core_error::<ConfinedIoError>();
    assert_core_error::<UnfinishedIoError<ConfinedWriter<NullIo, 1, 4>>>();

    let mut r = TinyReader::cursor(b"abcd");
    assert_eq!(r.fill_buf().unwrap(), b"abcd");
    r.consume(2);
    let mut two = [0u8; 2];
    r.read_exact(&mut two).unwrap();
    assert_eq!(&two, b"cd");
    assert_eq!(r.count_u8(), 4);
    assert!(r.release().is_eof());

    let mut over_r = ConfinedReader::<_, 0, 3>::cursor(b"abcd");
    let err = over_r.read_exact(&mut [0u8; 4]).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnexpectedEof);
    assert_eq!(over_r.count(), 0);
    assert_eq!(over_r.release().remaining_slice(), b"abcd");

    let mut zeros = ConfinedReader::<_, 0, 4>::zeros();
    let mut zbuf = [0xFFu8; 4];
    zeros.read_exact(&mut zbuf).unwrap();
    assert_eq!(zbuf, [0; 4]);
    assert_eq!(zeros.count(), 4);
    assert_eq!(zeros.release().count(), 4);

    let mut storage = [0u8; 4];
    let mut w = ConfinedWriter::<_, 2, 3>::new(&mut storage[..]);
    assert!(w.check().is_err());
    w.write_all(b"ab").unwrap();
    assert_eq!(w.write(b"cd").unwrap_err().kind(), ErrorKind::UnexpectedEof);
    assert_eq!(w.count(), 2);
    let _ = w.try_release().unwrap();
    assert_eq!(&storage, b"ab\0\0");

    let mut out = [0u8; 3];
    let mut cio = ConfinedIo::<_, 2, 3, 2, 3>::from_pair(&b"xyz"[..], &mut out[..]);
    let mut three = [0u8; 3];
    cio.read_exact(&mut three).unwrap();
    cio.write_all(&three).unwrap();
    assert_eq!(cio.counts(), (3, 3));
    let _ = cio.try_release().unwrap();
    assert_eq!(&out, b"xyz");

    let io_err = IoError::from(ConfinedIoError::Oversize { count: 5, max: 4 });
    assert_eq!(io_err.kind(), ErrorKind::UnexpectedEof);
}

#[cfg(feature = "alloc")]
#[test]
fn alloc_confined_buffers_and_error_downcast_work_without_std() {
    use amplify_io::IoError;
    use amplify_io::alloc::string::String;
    use amplify_io::alloc::vec::Vec;
    use amplify_io::traits::Write;
    use confined_io::{ConfinedIoError, ConfinedReader, ConfinedWriter};

    let mut writer = ConfinedWriter::<Vec<u8>, 2, 5>::vec();
    writer.write_all(b"abcde").unwrap();
    let over = writer.write(b"!").unwrap_err();
    assert_eq!(
        ConfinedIoError::from_amplify_error(&over),
        Some(ConfinedIoError::Oversize { count: 6, max: 5 })
    );
    let cloned: IoError = over.clone();
    assert_eq!(
        ConfinedIoError::from_amplify_error(&cloned),
        Some(ConfinedIoError::Oversize { count: 6, max: 5 })
    );

    #[cfg(feature = "confined")]
    {
        use amplify_io::Cursor;
        let confined_vec = writer.clone().into_confined().unwrap();
        assert_eq!(confined_vec.as_slice(), b"abcde");

        let read_vec = ConfinedReader::<_, 2, 5>::read_confined_io(Cursor::new(b"hello")).unwrap();
        assert_eq!(read_vec.as_slice(), b"hello");

        let read_str =
            ConfinedReader::<_, 1, 8>::read_confined_string_io(Cursor::new(b"strict")).unwrap();
        assert_eq!(read_str.as_str(), "strict");
    }

    let mut text = String::new();
    ConfinedReader::<_, 1, 6>::cursor(b"ok")
        .read_to_eof_string_io(&mut text)
        .unwrap();
    assert_eq!(text, "ok");
    assert_eq!(writer.try_release().unwrap(), b"abcde");
}

#[cfg(feature = "std")]
mod std_integration {
    use std::collections::{HashSet, VecDeque};
    use std::error::Error as _;
    use std::io::{self, Cursor, Read, Write};
    #[cfg(all(any(unix, target_os = "wasi"), not(miri)))]
    use std::os::fd::{AsFd, AsRawFd};
    use std::thread;

    use amplify_num::u24;
    use confined_io::amplify_io::{
        CursorDeque, IoCounter, IoError, IoPair, NullIo, ReadCounter, SplitIo, WriteCounter,
    };
    use confined_io::{
        ConfinedIo, ConfinedIoError, ConfinedReader, ConfinedWriter, LargeIo, LargeReader,
        LargeWriter, MediumIo, MediumReader, MediumWriter, NonEmptyIo, NonEmptyReader,
        NonEmptyWriter, SmallIo, SmallReader, SmallWriter, TinyIo, TinyReader, TinyWriter, U8MAX,
        UnfinishedIoError, ZERO,
    };

    #[test]
    fn standalone_stream_aliases_errors_and_counters_interoperate() {
        let mut tr = TinyReader::new(Cursor::new(b"tiny".as_slice()));
        let mut four = [0u8; 4];
        tr.read_exact(&mut four).unwrap();
        assert_eq!(tr.count_u8(), 4);
        let sr: SmallReader<_> = tr.widen();
        assert_eq!(sr.count_u16(), 4);
        let mr: MediumReader<_> = sr.widen();
        assert_eq!(mr.count_u24(), u24::with(4));
        let lr: LargeReader<_> = mr.widen();
        assert_eq!(lr.count_u32(), 4);
        let _ = lr.release();

        let mut tw: ConfinedWriter<Vec<u8>, ZERO, U8MAX> = TinyWriter::with_capacity(16);
        let _: ConfinedReader<NullIo, ZERO, U8MAX> = ConfinedReader::new(NullIo);
        let _: NonEmptyReader<NullIo, 8> = NonEmptyReader::new(NullIo);
        tw.write_all(b"frame").unwrap();
        assert_eq!(tw.count_u8(), 5);
        let sw: SmallWriter<Vec<u8>> = tw.widen();
        assert_eq!(sw.count_u16(), 5);
        let mw: MediumWriter<Vec<u8>> = sw.widen();
        assert_eq!(mw.count_u24(), u24::with(5));
        let lw: LargeWriter<Vec<u8>> = mw.widen();
        assert_eq!(lw.count_u32(), 5);
        assert_eq!(lw.release().as_slice(), b"frame");

        let unf = NonEmptyWriter::<Vec<u8>, 16>::vec()
            .try_release()
            .unwrap_err();
        assert_eq!(unf.to_string(), unf.error.to_string());
        assert!(format!("{unf:?}").contains("UnfinishedIoError"));
        assert!(unf.source().is_some());
        let (_, raw_err) = unf.into_parts();
        assert_eq!(raw_err, ConfinedIoError::Undersize { count: 0, min: 1 });

        let over_err = ConfinedIoError::Oversize { count: 10, max: 8 };
        let io_err: io::Error = over_err.into();
        assert_eq!(ConfinedIoError::from_io_error(&io_err), Some(over_err));
        let amp_err: IoError = over_err.into();
        let amp_clone = amp_err.clone();
        assert_eq!(amp_err.kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(amp_err, amp_clone);
        assert_eq!(
            ConfinedIoError::from_amplify_error(&amp_clone),
            Some(over_err)
        );
        let mut err_set = HashSet::new();
        assert!(err_set.insert(amp_err));
        assert!(!err_set.insert(amp_clone));

        // ReadCounter::repeat / repeat_with_count / zeros with ConfinedReader.
        let mut unbounded = ReadCounter::repeat(b'x');
        assert_eq!(
            unbounded.read_to_end(&mut Vec::new()).unwrap_err().kind(),
            io::ErrorKind::OutOfMemory
        );
        assert_eq!(unbounded.count(), 0);

        let mut rep = ReadCounter::repeat_with_count(b'z', 10);
        let mut bounded_four = Vec::new();
        assert_eq!(
            ConfinedReader::<_, 1, 4>::new(&mut rep)
                .read_to_end(&mut bounded_four)
                .unwrap(),
            4
        );
        assert_eq!(bounded_four.as_slice(), b"zzzz");
        assert_eq!(rep.count(), 14);

        let over = ConfinedReader::<_, 1, 4>::new(&mut rep)
            .read_to_eof(&mut Vec::new())
            .unwrap_err();
        assert_eq!(
            ConfinedIoError::from_io_error(&over),
            Some(ConfinedIoError::Oversize { count: 5, max: 4 })
        );
        assert_eq!(rep.count(), 19);

        let mut zeros = ReadCounter::zeros();
        let mut exact_four = Vec::new();
        ConfinedReader::<_, 4, 4>::new((&mut zeros).take(4))
            .read_to_end(&mut exact_four)
            .unwrap();
        assert_eq!(exact_four.as_slice(), &[0, 0, 0, 0]);
        assert_eq!(zeros.count(), 4);

        // Bounded write CursorDeque via ConfinedWriter::cursor_deque and
        // CursorDeque::with_write_limit.
        let mut limited = CursorDeque::with_write_limit(VecDeque::new(), 5);
        limited.set_position(2);
        let mut cw_lim = ConfinedWriter::<_, 1, 5>::new(limited);
        cw_lim.write_all(b"xyz").unwrap();
        assert_eq!(
            cw_lim
                .try_release()
                .unwrap()
                .into_inner()
                .into_iter()
                .collect::<Vec<_>>(),
            b"\0\0xyz"
        );

        // In-memory IoCounter + IoPair + SplitIo + ConfinedIo composition.
        let raw_pair = IoCounter::from_pair(
            Cursor::new(b"hello".as_slice()),
            WriteCounter::with(Vec::<u8>::new()),
        );
        let mut confined_pair: ConfinedIo<_, 2, 8, 2, 8> = ConfinedIo::from(raw_pair);
        let mut prefix = [0u8; 2];
        confined_pair.read_exact(&mut prefix).unwrap();
        assert_eq!(&prefix, b"he");
        let (mut r_half, mut w_half) = confined_pair.split().unwrap();
        let mut msg = String::new();
        r_half.read_to_string(&mut msg).unwrap();
        assert_eq!(msg, "llo");
        w_half.write_all(b"ack").unwrap();
        let rejoined = ConfinedIo::<IoCounter<IoPair<_, _>>, 2, 8, 2, 8>::join(r_half, w_half);
        assert_eq!(rejoined.counts(), (5, 3));
        let inner_counter = rejoined.try_release().unwrap();
        assert_eq!(inner_counter.counts(), (5, 3));
        let (_, _, pair) = inner_counter.into_parts();
        let (_, wc) = pair.into_parts();
        assert_eq!(wc.count(), 3);
        assert_eq!(wc.into_writer(), b"ack");
    }

    #[cfg(feature = "confined")]
    mod confined_bridges {
        use std::collections::VecDeque;
        use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};

        use confined_io::amplify_io::{CursorDeque, NullIo};
        use confined_io::confined::{self, Confined, TinyDeque, tiny_deque};
        use confined_io::{
            self as io_confined, ConfinedIoError, ConfinedWriter, NonEmptyReader, NonEmptyWriter,
            UnfinishedIoError,
        };

        #[test]
        fn constants_errors_and_collection_bridges_match_confined() {
            assert_eq!(io_confined::ZERO, confined::ZERO);
            assert_eq!(io_confined::ONE, confined::ONE);
            assert_eq!(io_confined::U8MAX, confined::U8MAX);
            assert_eq!(io_confined::U16MAX, confined::U16MAX);
            assert_eq!(io_confined::U24MAX, confined::U24MAX);
            assert_eq!(io_confined::U32MAX, confined::U32MAX);
            assert_eq!(io_confined::U40MAX, confined::U40MAX);
            assert_eq!(io_confined::U48MAX, confined::U48MAX);
            assert_eq!(io_confined::U56MAX, confined::U56MAX);
            assert_eq!(io_confined::U64MAX, confined::U64MAX);

            let non_empty_bytes =
                NonEmptyReader::<_, 8>::read_confined(Cursor::new(b"rgb")).unwrap();
            assert_eq!(non_empty_bytes.as_slice(), b"rgb");
            let non_empty_str =
                NonEmptyReader::<_, 8>::read_confined_string(Cursor::new("lnp")).unwrap();
            assert_eq!(non_empty_str.as_str(), "lnp");

            let cap_ok = NonEmptyWriter::<Vec<u8>, 16>::try_with_capacity(8).unwrap();
            let unf = cap_ok.into_confined().unwrap_err();
            let (_, raw_err) = unf.into_parts();
            assert_eq!(confined::Error::from(raw_err), confined::Error::Undersize {
                len: 0,
                min_len: 1
            });
            let over_err = ConfinedIoError::Oversize { count: 10, max: 8 };
            assert_eq!(confined::Error::from(over_err), confined::Error::Oversize {
                len: 10,
                max_len: 8
            });

            let unf_sample = UnfinishedIoError {
                stream: NullIo,
                error: ConfinedIoError::Undersize { count: 0, min: 1 },
            };
            let _: io::Error = unf_sample.into();
            let _: confined::Error = unf_sample.into();
        }

        #[test]
        fn cursor_deque_borrows_confined_deque_via_as_unconfined_and_finalizes_writes() {
            // Read/seek CursorDeque over `deque.as_unconfined()` without
            // exposing `&mut VecDeque<u8>`.
            let deque: TinyDeque<u8> = tiny_deque![b'h', b'i', b'!'];
            let mut cursor = CursorDeque::new(deque.as_unconfined());
            cursor.seek(SeekFrom::Start(1)).unwrap();
            let mut out = [0u8; 2];
            cursor.read_exact(&mut out).unwrap();
            assert_eq!(&out, b"i!");

            cursor.seek(SeekFrom::Start(1)).unwrap();
            let text = Confined::<String, 1, 4>::try_from_read(&mut cursor).unwrap();
            assert_eq!(text.as_str(), "i!");

            // Bounded write CursorDeque via ConfinedWriter::cursor_deque and
            // CursorDeque::with_write_limit.
            let mut cw = ConfinedWriter::<_, 2, 6>::cursor_deque();
            assert_eq!(cw.as_unconfined().write_limit(), 6);
            cw.write_all(b"abcd").unwrap();
            let confined_dq = cw.into_confined().unwrap();
            assert_eq!(confined_dq.iter().copied().collect::<Vec<_>>(), b"abcd");

            let mut limited = CursorDeque::with_write_limit(VecDeque::new(), 5);
            limited.set_position(2);
            let mut cw_lim = ConfinedWriter::<_, 1, 5>::new(limited);
            cw_lim.write_all(b"xyz").unwrap();
            assert_eq!(
                cw_lim
                    .into_confined()
                    .unwrap()
                    .iter()
                    .copied()
                    .collect::<Vec<_>>(),
                b"\0\0xyz"
            );
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "Miri does not support OS pipes")]
    fn confined_io_end_to_end_framed_protocol_with_split_and_counters() {
        let (pipe_a_r, pipe_a_w) = io::pipe().unwrap();
        let (pipe_b_r, pipe_b_w) = io::pipe().unwrap();

        let client_raw = IoCounter::from_pair(pipe_b_r, pipe_a_w);
        let mut server_raw = IoPair::new(pipe_a_r, pipe_b_w);

        #[cfg(all(any(unix, target_os = "wasi"), not(miri)))]
        {
            assert!(client_raw.as_stream().as_reader().as_fd().as_raw_fd() >= 0);
            assert!(client_raw.as_stream().as_writer().as_raw_fd() >= 0);
        }

        let server_job = thread::spawn(move || {
            let mut req = [0u8; 5];
            server_raw.read_exact(&mut req).unwrap();
            assert_eq!(&req, b"HELLO");
            server_raw.write_all(b"WORLD!").unwrap();
        });

        let client_confined: NonEmptyIo<_, 8> = ConfinedIo::new(client_raw);
        let (mut r_half, mut w_half) = client_confined.split().unwrap();

        w_half.write_all(b"HELLO").unwrap();
        w_half.flush().unwrap();

        let mut reply = String::new();
        r_half.read_to_string(&mut reply).unwrap();
        assert_eq!(reply, "WORLD!");

        let reunited = NonEmptyIo::<IoCounter<IoPair<_, _>>, 8>::join(r_half, w_half);
        assert!(reunited.is_satisfied());
        assert_eq!(reunited.counts(), (6, 5));

        let tiny: TinyIo<_> = reunited.widen();
        assert_eq!(tiny.read_count_u8(), 6);
        assert_eq!(tiny.write_count_u8(), 5);
        let small: SmallIo<_> = tiny.widen();
        assert_eq!(small.read_count_u16(), 6);
        assert_eq!(small.write_count_u16(), 5);
        let medium: MediumIo<_> = small.widen();
        assert_eq!(medium.read_count_u24(), u24::with(6));
        assert_eq!(medium.write_count_u24(), u24::with(5));
        let large: LargeIo<_> = medium.widen();
        assert_eq!(large.read_count_u32(), 6);
        assert_eq!(large.write_count_u32(), 5);

        let counted = large.release();
        assert_eq!(counted.counts(), (6, 5));

        server_job.join().unwrap();

        let unf_sample = UnfinishedIoError {
            stream: NullIo,
            error: ConfinedIoError::Undersize { count: 0, min: 1 },
        };
        let _: io::Error = unf_sample.into();
        let _: IoError = unf_sample.into();
    }
}
