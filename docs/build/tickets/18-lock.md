---
type: Ticket
title: "The lock"
description: "Builds the lock that encrypts the map data of a shared snapshot, in Rust and in the browser."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["17"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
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

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
