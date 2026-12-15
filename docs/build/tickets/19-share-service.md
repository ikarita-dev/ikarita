---
type: Ticket
title: "The share service"
description: "Builds the share service on Cloudflare Workers with R2, and the shared page."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["18", "22"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T00:07:51+09:00" }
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

Built on `feat/step-19-share-service`. The share service is one Worker in
Rust (`worker` 0.9.0, built with `worker-build` 0.9.0) with an R2 bucket,
three rate limiting bindings, the assets and a daily cron. Its code is
written against one seam (`Platform`), so the unit tests run natively
with a stand-in (`cargo test -p ikarita-share-service`, 24 tests): each
check of `POST` in its order, `GET`, `DELETE`, the exact limits, the
headers and the `Cache-Control` of each route, the pages, the time
offset, the log of a failure with no identifier, address or header
(`14f`), and the sweep (only expired shares, at most 40 calls). The forms
and the routes of the API version 1 are in the module `api` of
`ikarita-share`, for step 20 too. `cargo test --test share` starts
`wrangler dev` 4.173.1 (pinned in `share-service/package-lock.json`;
local mode, no account) and runs the tests of `14b` and `14f` against it
(6 tests, also a restart two days later on the same bucket and the cron
through `/cdn-cgi/local/scheduled`). The view of the service is four
files with no inline code (`crates/view/src/service.rs`); the joined
script of the view starts a shared page when it has no data block, keeps
`k=<key>` first and shows the line of a shared page. `cargo xtask view`
writes the view and the pages of the service (or `--out` a folder for the
tests) and `--check` compares them. The new browser spec
`shared.spec.js` runs the tests of `14e` against the real service in
Chromium, Firefox and WebKit. The CI has the jobs `service` and `view`,
and the job `browser` builds the Worker. `worker` always brings `chrono`,
which is unmaintained: D164 ignores that one advisory and bans `chrono`
except through `worker`. Privacy test 3 of `14a` is left for step 20.
The rules where the specs were silent are in `14b`, `14e`, `14f`, `16a`,
`16b` and `16d`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
