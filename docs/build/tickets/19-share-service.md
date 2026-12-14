---
type: Ticket
title: "The share service"
description: "Builds the share service on Cloudflare Workers with R2, and the shared page."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["18"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-14T21:03:51+09:00" }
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

## Open issues to settle first

Not tickets, so not in `x-wayfinder-blocked-by`. The lead takes each one to the owner before this step starts.

- [The parse in a child process (D156)](/issues/01-parse-in-a-child-process.md)
- [Many different paths in a hostile file make the facts add up](/issues/02-many-paths-in-a-hostile-file.md)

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
