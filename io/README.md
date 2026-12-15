# Byte-confined streaming I/O

`confined_io` provides stateful, byte-counting `std::io` adapters with
compile-time `MIN..=MAX` byte transfer bounds matching the conventions of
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
| `confined` |   yes   | Re-exports `confined_io::confined`; adds `read_confined`, `read_confined_string`, `into_confined`, `try_with_capacity`, and `From<...> for confined::Error` |
| `all`      |   no    | Enables all optional features (`confined`)                                                                                                                |

Disable default features (`default-features = false`) when you only need
bounded `std::io` streams without `confined` collections.

## Usage

```rust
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
# Ok::<(), std::io::Error>(())
```

## Accounting & Security Notes

Only transfers through `ConfinedReader`, `ConfinedWriter`, or `ConfinedIo` are
counted and bounded. Shared handles obtained via `as_unconfined()`, `AsRef`,
OS descriptor/socket traits, or `amplify_io` split socket halves can perform
uncounted I/O; see [SECURITY.md](../SECURITY.md).

## License

Licensed under the [Apache License, Version 2.0](../LICENSE).
