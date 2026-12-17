# Byte-confined streaming I/O

`confined_io` provides stateful, byte-counting `no_std` and `std::io` adapters
with compile-time `MIN..=MAX` byte transfer bounds matching the conventions of
[`confined`](../README.md):

- `ConfinedReader<R, MIN, MAX>` — enforces `MIN..=MAX` bytes read without
  over-reading past `MAX` from the inner stream.
- `ConfinedWriter<W, MIN, MAX>` — enforces `MIN..=MAX` bytes written, rejecting
  oversized writes before mutating the underlying writer.
- `ConfinedIo<S, READ_MIN, READ_MAX, WRITE_MIN, WRITE_MAX>` — enforces
  independent read and write byte bounds on bidirectional streams and splits
  into `(ConfinedReader, ConfinedWriter)` halves via `amplify_io::SplitIo`.
- `ConfinedIoError` and `UnfinishedIoError<S>` — typed bound-violation errors
  with round-trip extraction from `std::io::Error` and `amplify_io::IoError`.
- Size constants (`ZERO`, `ONE`, `U8MAX..=U64MAX`) and ready-made aliases
  (`Tiny*`, `Small*`, `Medium*`, `Large*`, `NonEmpty*`).

## Installation

```toml
[dependencies]
confined_io = { git = "https://github.com/rust-amplify/confined" }
```

### Cargo features

| Feature    | Default | What it adds                                                                                                                                              |
|------------|:-------:|-----------------------------------------------------------------------------------------------------------------------------------------------------------|
| *(none)*   |    —    | `core`-only `no_std` adapters (`ConfinedReader`, `ConfinedWriter`, `ConfinedIo`, `ConfinedIoError`, `UnfinishedIoError`, and size aliases)                |
| `alloc`    |   no    | Heap-backed `Vec<u8>`, `VecDeque<u8>`, and `CursorDeque` constructors, `read_to_eof_io`, and `Arc`-shared `ConfinedIoError` payloads in `IoError`         |
| `std`      |   yes   | Enables `alloc` plus `std::io::{Read, BufRead, Write}`, `SplitIo`, and OS descriptor/socket trait integrations                                            |
| `confined` |   yes   | Re-exports `confined_io::confined`; adds `read_confined*`, `into_confined`, `try_with_capacity`, and `From<...> for confined::Error`                      |
| `all`      |   no    | Enables all optional features (`std`, `alloc`, `confined`)                                                                                                |

Disable default features (`default-features = false`) for bare-metal `core`
`no_std` builds, or select `features = ["alloc", "confined"]` for heap-backed
`no_std` builds without `std`.

## Usage

### `no_std` (`core` / `alloc`)

```rust
use confined_io::amplify_io::traits::{Read, Write};
use confined_io::{ConfinedReader, TinyWriter};

let mut sink = TinyWriter::sink();
sink.write_all(b"no_std")?;
assert_eq!(sink.count_u8(), 6);

let mut core_reader = ConfinedReader::<_, 1, 8>::cursor(b"frame");
let mut five = [0u8; 5];
core_reader.read_exact(&mut five)?;
assert_eq!(&five, b"frame");
# Ok::<(), confined_io::amplify_io::IoError>(())
```

### `std`

```rust
# #[cfg(feature = "std")]
# fn main() -> std::io::Result<()> {
use std::io::{Cursor, Read, Seek, SeekFrom, Write};

use confined_io::amplify_io::{CursorDeque, IoCounter, IoPair, SplitIo};
use confined_io::{ConfinedIo, ConfinedReader, ConfinedWriter};

let mut reader = ConfinedReader::<_, 1, 8>::new(Cursor::new(b"frame".as_slice()));
let mut raw = Vec::new();
reader.read_to_end(&mut raw)?;
assert_eq!(raw.as_slice(), b"frame");

# #[cfg(feature = "confined")]
# {
use confined_io::confined::{Confined, tiny_deque};

let payload = ConfinedReader::<_, 1, 8>::read_confined(Cursor::new(b"frame"))?;
assert_eq!(payload.as_slice(), b"frame");

let mut writer = ConfinedWriter::<_, 2, 8>::cursor_deque();
writer.write_all(b"abcd")?;
let deque = writer.into_confined()?;
assert_eq!(deque.len(), 4);

let fixed = tiny_deque![b'a', b'b', b'c'];
let mut cursor = CursorDeque::new(fixed.as_unconfined());
cursor.seek(SeekFrom::Start(1))?;
let text = Confined::<String, 1, 4>::try_from_read(&mut cursor)?;
assert_eq!(text.as_str(), "bc");
# }

let stream = ConfinedIo::<_, 2, 8, 2, 8>::new(IoCounter::from_pair(
    Cursor::new(b"pong".as_slice()),
    Vec::<u8>::new(),
));
let (mut r, mut w) = stream.split()?;
let mut buf = [0u8; 4];
r.read_exact(&mut buf)?;
w.write_all(b"ok")?;
let reunited = ConfinedIo::<IoCounter<IoPair<_, _>>, 2, 8, 2, 8>::join(r, w);
assert_eq!(reunited.counts(), (4, 2));
# Ok(())
# }
# #[cfg(not(feature = "std"))]
# fn main() {}
```

## Accounting & Security Notes

Only transfers through `ConfinedReader`, `ConfinedWriter`, or `ConfinedIo` are
counted and bounded. Shared handles obtained via `as_unconfined()`, `AsRef`,
OS descriptor/socket traits, or `amplify_io` split socket halves can perform
uncounted I/O; see [SECURITY.md](../SECURITY.md).

## License

Licensed under the [Apache License, Version 2.0](../LICENSE).
