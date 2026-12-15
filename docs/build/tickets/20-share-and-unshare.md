---
type: Ticket
title: "share and unshare"
description: "Builds the commands share and unshare against the share service."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["19"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T01:00:00+09:00" }
---

## Question

Build the commands `share` and `unshare`, which send a locked snapshot to
the share service and remove it.

This is step 20 of [the build order](/spec/16c-build-order.md), in
milestone M4 of [the build map](/build/map.md).

## Spec files

- [Sharing: the commands](/spec/14c-share-commands.md) (`14c`)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md) (`10c`)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md) (`14a`)

## Blocked by

- [The share service](/build/tickets/19-share-service.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- the tests of [`14c`](/spec/14c-share-commands.md) against `wrangler
  dev`.

## Expected files

None named in `16c`.

## Answer

Built on `feat/step-20-share-unshare`. `ikarita share [position]` makes
the snapshot with the code of `open` (one module, `commands/now.rs`, for
both), with `mode` `shared`, locks it with the lock of step 18, sends it
with a new delete token (only its SHA-256 leaves the computer), checks the
answer, records the token in `shares.json` (folder 700, file 600, an
exclusive lock, a temporary file and a rename; a damaged record is never
overwritten and stops `share` before any request), and prints the link
with the key and the position after `#`. `share --list` reads only the
record; `unshare` takes a link or an identifier and needs no repository.
The address of the service is checked and normalised as `14a` says; the
default `https://ikarita.dev` is built from the name in one place. The
HTTP client is `ureq` 3.6 with `rustls` 0.23 and its `ring` provider, and
the root certificates of the system through `rustls-native-certs`: the
`rustls-platform-verifier` that `14c` named brings on `wasm32` a crate
with `CDLA-Permissive-2.0`, which `cargo deny` refuses (`14c`, `16d`). It
sends only the headers of `14c` (no `Accept`), follows no redirect, has
10 and 60 seconds, and obeys `HTTPS_PROXY`, `ALL_PROXY` and `NO_PROXY`.
`cargo test --test share` runs the tests of `14c` against `wrangler dev`
(14 new tests, 20 in all): the exact request through a recording server,
the snapshot inside the stored bytes equal to the one of `open --out`
except `made` and `mode` (privacy test 3 of `14a`), each error of the
table (a stopped service, one that never answers for 60 seconds, a
service with no view of this version, a map over 2 MiB locked, 20 quick
shares, HTML, a redirect), the record (modes, two shares at the same
time, a record that cannot be written), and each row of `unshare` (`204`,
`404`, `410` after the service moved two days, `403`, no answer, a
time-out, an error of the API, HTML). `tests/commands/share.rs` checks
what needs no service, and the help texts are the texts of `10c`. In the
browser, the global setup runs `share` of the release build, and
`shared.spec.js` opens the printed link at its position with the dates of
the answer. No test sends a request outside `localhost`. The rules where
the specs were silent are in `14c` (also the shape `{ id }` of `commit`,
since D162), `10d`, `14a`, `16b` and `16d`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
