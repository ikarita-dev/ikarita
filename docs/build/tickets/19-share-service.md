---
type: Ticket
title: "The share service"
description: "Builds the share service on Cloudflare Workers with R2, and the shared page."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["18", "22"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:04:00+09:00" }
---

## Question

Build the share service, in Rust on Cloudflare Workers with R2, its safety
rules and the shared page.

This is step 19 of [the build order](/spec/16c-build-order.md), in
milestone M4 of [the build map](/build/map.md).

## Spec files

- [The share service](/spec/14b-share-service.md) (`14b`)
- [Sharing: the shared page](/spec/14e-shared-page.md) (`14e`)
- [The share service: safety and own hosting](/spec/14f-share-service-safety.md) (`14f`)
- [The repository of ikarita: layout and rules of the code](/spec/16a-repository.md) (`16a`)

## Blocked by

- [The lock](/build/tickets/18-lock.md)
- [The parse in a child process](/build/tickets/22-parse-in-a-child-process.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- the job `service` with the tests of [`14b`](/spec/14b-share-service.md)
  and [`14f`](/spec/14f-share-service-safety.md); the tests of
  [`14e`](/spec/14e-shared-page.md) in the job `browser`; the job `view`.

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
