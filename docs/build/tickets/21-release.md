---
type: Ticket
title: "The release"
description: "Builds the release workflow and the README, and releases ikarita v0 as version 0.1.0."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"]
x-ikarita-milestone: "M5"
tags: [ikarita, build, m5]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T00:18:16+09:00" }
---

## Question

Build `release.yml` and the sections of `README.md`, and check the release
from end to end in a fork. The release of version 0.1.0 follows the
owner's approval of M5.

This is step 21 of [the build order](/spec/16c-build-order.md), in
milestone M5 of [the build map](/build/map.md).

## Spec files

- [The repository of ikarita: the tests, the CI and the release](/spec/16b-tests-release.md) (`16b`)
- [The repository of ikarita: layout and rules of the code](/spec/16a-repository.md) (`16a`)

## Blocked by

- [The workspace](/build/tickets/01-workspace.md)
- [The model](/build/tickets/02-model.md)
- [The command runner](/build/tickets/03-command-runner.md)
- [The core: from the facts to the map data](/build/tickets/04-core-map-data.md)
- [The Rust reader: crates and modules](/build/tickets/05-rust-reader-crates-modules.md)
- [The Rust reader: relations](/build/tickets/06-rust-reader-relations.md)
- [The Go reader](/build/tickets/07-go-reader.md)
- [The Wrangler reader and the join](/build/tickets/08-wrangler-reader-and-join.md)
- [The patterns](/build/tickets/09-patterns.md)
- [Levels, change and impact](/build/tickets/10-levels-change-impact.md)
- [The places](/build/tickets/11-places.md)
- [The pages of the committed map](/build/tickets/12-committed-map-pages.md)
- [git, map and check](/build/tickets/13-git-map-check.md)
- [Freshness](/build/tickets/14-freshness.md)
- [The skill](/build/tickets/15-skill.md)
- [The compared point and the age of a description](/build/tickets/16-compared-point-description-age.md)
- [The interactive page and open](/build/tickets/17-interactive-page-and-open.md)
- [The lock](/build/tickets/18-lock.md)
- [The share service](/build/tickets/19-share-service.md)
- [share and unshare](/build/tickets/20-share-and-unshare.md)

## Open issues to settle first

Not tickets, so not in `x-wayfinder-blocked-by`. Both are settled by D165 (closed on 2026-12-16).

- [A very large flat function is refused](/issues/03-large-flat-function-is-refused.md): accepted as a known limit, in the README.
- [A submodule at Docs in another letter case is not seen](/issues/04-submodule-docs-in-another-letter-case.md): fixed.

## Acceptance

- `release.yml`, with the input `service`; the sections of `README.md`.

## Checks

- `release.yml` runs to the end on a tag of a test version in a fork, with
  a service of its own (the input `service`) and with `cargo publish
  --workspace --dry-run` in place of step 8; the four binaries run their
  smoke test. `cargo publish --workspace` needs a recent cargo: the
  builder verifies the minimum version of cargo for it and uses that
  version or a newer one in this check.

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
