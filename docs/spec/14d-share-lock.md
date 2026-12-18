---
type: Spec
title: "ikarita v0 spec — sharing: the lock"
description: "Specifies the lock of a snapshot byte for byte: the compression, AES-256-GCM, the key, the nonce, the layout of the locked bytes, the limits of size, the libraries, the versions of the layout and a test vector."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T15:20:00+09:00" }
---

This file specifies the lock of a snapshot: how the tool makes the locked
bytes and how the view in the browser unlocks them, byte for byte, with a
test vector that both must pass.

The snapshot itself is in
[Sharing: the snapshot and the link](/spec/14a-sharing.md). The messages
that the browser shows when an unlock fails are in
[Sharing: the shared page](/spec/14e-shared-page.md). The service, which
stores the locked bytes and cannot read them, is in
[The share service](/spec/14b-share-service.md).

# The lock

The tool locks the snapshot on the computer of the developer. The share
service stores only locked bytes and cannot read them (D83). The script of
the view unlocks them in the browser with the Web Crypto API. This section
gives each byte, so that the tool and the view agree.

## The steps of the tool

1. Encode the snapshot as UTF-8 bytes (the encoding of
   [Sharing: the snapshot and the link](/spec/14a-sharing.md)). This is
   the **plain text**. If it is larger than 33554432 bytes (32 MiB), stop
   with the error `too-large` of
   [Sharing: the commands](/spec/14c-share-commands.md).
2. Compress the plain text with raw DEFLATE (RFC 1951, no zlib header, no
   checksum), at the best compression level. This is the **compressed
   text**.
3. Take a new key: 32 bytes (256 bits) from the random source of the
   system. Take a new nonce: 12 bytes (96 bits) from the same source. A key
   and a nonce are never used two times (D83).
4. Encrypt the compressed text with AES-256-GCM: the key of step 3, the
   nonce of step 3, a tag of 16 bytes (128 bits), and the additional
   authenticated data `49 4B 53 31` (the ASCII text `IKS1`).
5. Write the **locked bytes**:

| Offset | Length | Content |
| --- | --- | --- |
| 0 | 4 | the magic and version: `49 4B 53 31` (`IKS1`) |
| 4 | 12 | the nonce |
| 16 | n | the ciphertext (n = the length of the compressed text) |
| 16 + n | 16 | the tag |

6. If the locked bytes are larger than 2097152 bytes (2 MiB), stop with
   the error `too-large`. The share service has the same limit
   ([The share service](/spec/14b-share-service.md), "Limits").
7. Keep the key in memory only, for the link. The key is never sent to the
   service and never written to a file (D83, D85).

The smallest valid locked item has 32 bytes (an empty ciphertext). The
magic is the additional authenticated data, so a changed magic also fails
the check of the tag.

## The steps of the view

1. Check that the locked bytes have at least 32 bytes and start with
   `IKS1`. Else the data is damaged.
2. Import the key: `crypto.subtle.importKey("raw", key, "AES-GCM", false,
   ["decrypt"])`.
3. Decrypt: `crypto.subtle.decrypt({ name: "AES-GCM", iv: bytes 4 to 15,
   additionalData: bytes 0 to 3, tagLength: 128 }, key, bytes from 16)`.
   A failure means a wrong key or damaged data. The view cannot tell them
   apart, and it shows one message for both.
4. Decompress with `new DecompressionStream("deflate-raw")`. Stop when the
   output becomes larger than 33554432 bytes: the data is damaged.
5. Decode the bytes as UTF-8 with `new TextDecoder("utf-8", { fatal: true
   })`, and parse the text as JSON.
6. Check that the view knows the values of `snapshot` and `now.format`.

The messages of each failure are in
[Sharing: the shared page](/spec/14e-shared-page.md).

## The lock in the browser

The button `Share` of the local page locks in the browser (D192;
[Sharing: the commands](/spec/14c-share-commands.md), "Share from the
page"), with the steps 1 to 7 of the tool and the same layout:

1. The UTF-8 bytes of the snapshot.
2. Raw DEFLATE with `new CompressionStream("deflate-raw")`, read with the
   same small code as the decompression. The compressed bytes can differ
   from those of `flate2`; each unlock opens both.
3. A new key of 32 bytes and a new nonce of 12 bytes from
   `crypto.getRandomValues`.
4. `crypto.subtle.encrypt({ name: "AES-GCM", iv: nonce, additionalData:
   IKS1, tagLength: 128 }, key, compressed)`. WebCrypto gives the
   ciphertext with the tag after it, the order of the layout.
5. The layout: `IKS1`, the nonce, then the ciphertext and the tag.
6. The limits: more than 33554432 bytes of plain text, or more than
   2097152 locked bytes, stop the share before any request.
7. The key stays in the memory of the page and in the link only. The key
   text is base64url with no padding, written by the small code of the
   page (no `Uint8Array.toBase64`).

## What the browser needs

The view needs these features of the browser. Each is in Chrome and Edge
103, Firefox 113 and Safari 16.4 and in each newer version (the browser
compatibility data of MDN, December 2026; D142):

| Feature | Chrome, Edge | Firefox | Safari |
| --- | --- | --- | --- |
| `crypto.subtle.importKey`, `crypto.subtle.decrypt` with AES-GCM | 37 | 34 | 7 |
| `DecompressionStream` | 80 | 113 | 16.4 |
| `DecompressionStream("deflate-raw")` | 103 | 113 | 16.4 |
| `CompressionStream("deflate-raw")`, `crypto.subtle.encrypt` with AES-GCM (the button `Share`) | 103 | 113 | 16.4 |

`crypto.subtle` exists only in a secure context (an `https` page, or
`http://localhost`). The view uses no newer feature, for example not
`Uint8Array.fromBase64` (Chrome 140) and not `Response.bytes()` (Chrome
132): it decodes base64url and reads a stream with its own small code.
Without a feature, the view shows the message `no-feature`, and the
button `Share` shows its reason and the command `ikarita share`. For the
copy of the link, `ClipboardItem` with a promise is in Chrome 98,
Firefox 127 and Safari 13.1; an older browser copies with `writeText`
(12f).

## Why raw DEFLATE

The browser has `DecompressionStream` with three formats that each browser
of "What the browser needs" supports: `gzip`, `deflate` (zlib) and `deflate-raw`. The
lock uses `deflate-raw`. It is the smallest of the three, and the checksum
of `gzip` and of `deflate` adds nothing, because the tag of AES-GCM already
proves that each byte is the byte that the tool wrote. Brotli and zstd are
not in each browser.

## The libraries of the tool

| Work | Crate | Licence |
| --- | --- | --- |
| raw DEFLATE | `flate2` (`DeflateEncoder`, `Compression::best()`), with its default Rust back end `miniz_oxide` | `MIT OR Apache-2.0`; `miniz_oxide`: `MIT OR Zlib OR Apache-2.0` |
| AES-256-GCM | `aes-gcm` (RustCrypto, the type `Aes256Gcm`) | `Apache-2.0 OR MIT` |
| the random source of the system | `getrandom` | `MIT OR Apache-2.0` |
| SHA-256 (the delete token) | `sha2` (RustCrypto) | `MIT OR Apache-2.0` |
| base64url | `base64` (`URL_SAFE_NO_PAD`) | `MIT OR Apache-2.0` |

Each licence is in the allowed list of
[The reader boundary](/spec/03a-reader-boundary.md). The builder checks
the licence of the version that `Cargo.lock` holds.

The versions of step 18: `flate2` 1.1.11 (`miniz_oxide` 0.9.1),
`aes-gcm` 0.11.1 (with no default feature, and the features `aes` and
`alloc`: the key and the nonce come from `getrandom`, not from the
crate), `getrandom` 0.4.4 and `base64` 0.23.1. Each other crate that they
bring has `MIT OR Apache-2.0` or `Apache-2.0 OR MIT`, except
`adler2` (`0BSD OR MIT OR Apache-2.0`) and `simd-adler32` (`MIT`).
`sha2` comes with the delete token (step 19).

## A new version of the layout

The magic `IKS1` names version 1 of the layout. A new version (`IKS2`) is
necessary for each change of: the order or the length of a field, the
cipher, the length of the key, the nonce or the tag, the additional
authenticated data, or the compression. A change of the snapshot document
is not a change of the layout: it changes `snapshot` only. The view of a
version of the tool unlocks each layout that this version can write. The
service checks only the magic of the first four bytes.

## The test vector

Each implementation of the lock (the Rust tool and the script of the view)
must give these bytes. The compressed text is given, because two DEFLATE
libraries can give different bytes for the same plain text.

| Item | Bytes (hexadecimal) |
| --- | --- |
| plain text | `7b22736e617073686f74223a317d0a` (`{"snapshot":1}` and LF) |
| compressed text (17 bytes) | `ab562ace4b2c28cec82f51b232ace50200` |
| key | `000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f` |
| key in a link | `AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8` |
| nonce | `a0a1a2a3a4a5a6a7a8a9aaab` |
| additional authenticated data | `494b5331` |
| ciphertext | `4d4e56e30ee72a71aa4ad66135d625dc70` |
| tag | `e34c6dd22a068da245e75c8d07c55334` |
| locked bytes (49 bytes) | `494b5331` `a0a1a2a3a4a5a6a7a8a9aaab` `4d4e56e30ee72a71aa4ad66135d625dc70` `e34c6dd22a068da245e75c8d07c55334` |

The file `crates/share/testdata/lock-vector.json` holds these values in
hexadecimal (and the key in a link as text). It is the one copy that the
tests read: the Rust tests of `ikarita-share` and the browser test of the
unlock. A test checks that the vector of the file is the vector of this
table: the parts of the locked bytes are the magic, the nonce, the
ciphertext and the tag of the table.

# The code

- **The tool.** `ikarita-share` always has the layout: the magic, the
  lengths and the two limits of size, and `has_magic`, which the service
  uses. Its feature `lock` adds `lock` (the steps 1 to 6 of the tool),
  `lock_compressed` (the steps 4 to 6 with a given key and nonce: only
  `lock` and the test vector call it), `compress`, the type `Key` (its
  `Debug` form never shows the bytes; `text` gives the key in a link) and
  `unlock` (the steps 1 to 4 of the view in Rust, for the tests). The
  errors of `lock` are `PlainTooLarge` and `LockedTooLarge` (both
  `too-large`), and `Random` when the random source of the system fails.
  `lock` checks the size of the plain text before the compression, and
  the size of the locked bytes before the encryption, so a refused item
  never makes a network request. The binary `ikarita` enables the
  feature; the service never does.
- **The view.** The script file `js/lock.js` of the view crate has the
  layout (the magic, the header, the largest plain text), the stream of a
  compression or a decompression with its limit, and the route of the
  shares: the lock of `Share` and the unlock both use them. The script
  file `js/unlock.js` has
  `lockFeatures()` (the features of "What the browser needs": a check
  of `crypto.subtle` with `importKey` and `decrypt`, so also of the
  secure context, of `TextDecoder`, and one `new
  DecompressionStream("deflate-raw")` in a `try`), `keyFromText(text)`
  and `unlock(locked, key)` (both `Uint8Array`; it gives the bytes of the
  plain text). Each failure of `unlock` (a short item, another magic, a
  failed decryption, a failed or too large decompression) throws one
  error, `wrong-key` (14e): the view cannot tell a wrong key from damaged
  data. `keyFromText` gives the 32 bytes of a key in a link, or null when
  the text is not exactly 43 characters of base64url, or when the two
  unused bits of its last character are not zero (so each key has one
  text only). Only the view of the service holds `js/unlock.js`; the
  local page holds `js/lock.js` for `Share`, and the page of
  `open --out` holds neither (D335).
- **The test page.** `crates/view/test-page/lock.html` loads the files
  `js/lock.js`, `js/unlock.js` and `js/sendshare.js` of the view itself, calls `keyFromText` and `unlock`,
  decodes the plain text, and reports it (or the error). It is only for
  the tests: no page of the tool or of the service holds it, and the
  package of the view crate leaves it out.
- **Test 3, until `share` exists.** The lock of the tool is the example
  `lock` of `ikarita-share` (`cargo run --package ikarita-share --features
  lock --example lock`). The global setup of `tests/browser/` locks with
  it the snapshot of the page of `example-fleet` (the text of its data
  block with each `\u003c` written back as `<`, and the LF at the end),
  and the test page unlocks it. When `share` exists, its snapshot is the
  same text except `made` and `mode` (`14a`).

# Tests

1. The tool: the lock of the compressed text of the test vector, with its
   key and its nonce, gives exactly its locked bytes.
2. The view, in a browser. The script of the view has one unlock
   function: the steps 1 to 4 of "The steps of the view". The view crate
   has a test page, which exists only in the tests and never in a page of
   the tool or of the service. The page calls the unlock function with
   the locked bytes and the key of the test vector, stops after the
   decompression, and reports the plain text. The test checks that the
   plain text is the plain text of the test vector. The shared page
   (`14e`) calls the same function.
3. Across the two: the tool locks the snapshot of `example-fleet` with its
   own compression, and the test page unlocks it and gets the same plain
   text.
4. A changed byte at each offset (magic, nonce, ciphertext, tag) makes the
   unlock fail.
5. Two runs of the lock on the same snapshot give two different keys and
   two different nonces.
6. A plain text of 33554433 bytes, and locked bytes of 2097153 bytes, are
   refused before any network request; 33554432 and 2097152 bytes are
   accepted. In the browser, a decompression to 33554433 bytes fails and
   one to 33554432 bytes does not.
7. In the browser: a key text of 42 or 44 characters, with a character
   out of base64url, or with an unused bit set is refused; with no
   `DecompressionStream`, `lockFeatures()` is false.
8. The lock of the button `Share`, through the test page in the three
   browsers: the seal of the compressed text of the test vector with its
   key and its nonce gives exactly its locked bytes and its key text; the
   lock of the snapshot of `example-fleet` opens with the unlock of the
   view and with the unlock of the tool (the example `unlock` of the
   share crate), and two locks have two keys and two nonces.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D83 | The lock; The steps of the tool; The steps of the view |
| D84 | The steps of the view |
| D85 | The steps of the tool (step 7) |
| D86 | The steps of the tool (step 6) |
| D142 | What the browser needs |
| D192 | The lock in the browser; Tests (8) |

# Related

- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [The share service](/spec/14b-share-service.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
