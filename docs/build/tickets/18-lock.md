---
type: Ticket
title: "The lock"
description: "Builds the lock that encrypts the map data of a shared snapshot, in Rust and in the browser."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["17"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:14:04+09:00" }
---

## Question

Build the lock: the encryption of the map data of a snapshot, in Rust
(`ikarita-share`) and in the browser, with one test vector for both.

This is step 18 of [the build order](/spec/16c-build-order.md), in
milestone M4 of [the build map](/build/map.md).

## Spec files

- [Sharing: the lock](/spec/14d-share-lock.md) (`14d`)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md) (`14a`)

## Blocked by

- [The interactive page and open](/build/tickets/17-interactive-page-and-open.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- the test vector in Rust (`ikarita-share` with `lock`), and in the
  browser through the test page of the lock of the view crate; the other
  tests of [`14d`](/spec/14d-share-lock.md).

## Expected files

None named in `16c`.

## Answer

Built on `feat/step-18-lock`. `ikarita-share` always has the layout
`IKS1` (the magic, the lengths, the limits of 32 MiB and 2 MiB, and
`has_magic` for the service); its feature `lock` adds the lock: raw
DEFLATE at the best level with `flate2` 1.1.11 (`miniz_oxide`),
AES-256-GCM with `aes-gcm` 0.11.1 and the additional authenticated data
`IKS1`, the key and the nonce from `getrandom` 0.4.4, the key in a link
with `base64` 0.23.1, the errors `PlainTooLarge` and `LockedTooLarge`
before any encryption, and an unlock in Rust for the tests. The binary
enables the feature; `share` and `unshare` are not wired (steps 19 and
20). The view has `js/unlock.js` in its joined script: the check of the
features, the key of a link (43 characters of base64url, no unused bit),
and one `unlock` function (Web Crypto, `DecompressionStream("deflate-raw")`
with a stop at 32 MiB, one error `wrong-key`). The test page
`crates/view/test-page/lock.html` loads that file and is not in the
package. The one test vector of `14d` is in
`crates/share/testdata/lock-vector.json`; the Rust tests and the new
browser spec `lock.spec.js` read it, and it passes in Rust, Chromium,
Firefox and WebKit, as do the other tests of `14d` (the snapshot of
example-fleet locked by the tool and unlocked in the browser, a changed
byte at each offset, two keys and nonces, the limits). Check 6 of the
automatic check of the page now also clicks `Fit` with the small card and
checks that no box is under the card or the line of facts (`12g`); it
passes in the three browsers. The rules where the specs were silent are
in `14d` ("The code"), `16a`, `16b` and `16d`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
