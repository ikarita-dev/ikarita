---
type: Ticket
title: "The interactive page and open"
description: "Builds the crate ikarita-view and the command open, which writes the interactive page."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["10", "11", "14", "15", "16"]
x-ikarita-milestone: "M3"
tags: [ikarita, build, m3]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:01:29+09:00" }
---

## Question

Build `ikarita-view`, the interactive page with its three views, and the
command `open` with `--out` and `--since`.

This is step 17 of [the build order](/spec/16c-build-order.md), in
milestone M3 of [the build map](/build/map.md).

## Spec files

- [The interactive page: the file and its areas](/spec/12a-interactive-page.md) (`12a`)
- [The interactive page: the map of a level](/spec/12b-page-map.md) (`12b`)
- [The interactive page: the views and the marks](/spec/12c-page-views.md) (`12c`)
- [The interactive page: the tree and the path](/spec/12d-page-tree-path.md) (`12d`)
- [The interactive page: the card](/spec/12e-page-card.md) (`12e`)
- [The interactive page: the position and the keys](/spec/12f-page-position-keys.md) (`12f`)
- [The interactive page: the grounds, the look and the tests](/spec/12g-page-grounds-tests.md) (`12g`)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md) (`10c`)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md) (`14a`)
- [The repository of ikarita: layout and rules of the code](/spec/16a-repository.md) (`16a`)

## Blocked by

- [Levels, change and impact](/build/tickets/10-levels-change-impact.md)
- [The places](/build/tickets/11-places.md)
- [Freshness](/build/tickets/14-freshness.md)
- [The skill](/build/tickets/15-skill.md)
- [The compared point and the age of a description](/build/tickets/16-compared-point-description-age.md)

## Acceptance

- `ikarita-view` and `ikarita open` with `--out` and `--since`.

## Checks

- the job `browser` in Chromium, Firefox and WebKit with the automatic
  check of [`12g`](/spec/12g-page-grounds-tests.md) on `example-shop` and
  on `example-fleet` with `example-fleet-before` as the compared point;
  the marks of the impact view against `expected/impact.json`; the size
  and the speed of the page ([`12g`](/spec/12g-page-grounds-tests.md),
  [`16b`](/spec/16b-tests-release.md)); the tests of the commands of
  [`10e`](/spec/10e-commands-tests.md) for `open`; the privacy tests 1, 2
  and 4 of [`14a`](/spec/14a-sharing.md).

## Expected files

None named in `16c`.

## Answer

Built in three slices and their repairs, all merged into `development`:
slice 17a (`ikarita open`, `--out` and `--since`, the page and the map
of a level), slice 17b (the views, the marks and the legend), slice 17c
(the tree, the path, the card, the position and the keys, the links to
the code), the repairs of [the audit of M3](/audit/2026-12-15-m3-audit.md)
(the size of the page, the zoom, the content policy, D162) and the fit
beside the card. The job `browser` runs the checks of this ticket in
Chromium, Firefox and WebKit (`tests/browser/`, 16b) and passed in the CI
at commit 04b5a2f. Left for M4, as 16b marks: privacy test 3 of
[`14a`](/spec/14a-sharing.md) (`share`), the test page of the lock
([`14d`](/spec/14d-share-lock.md)) and the tests of
[`14e`](/spec/14e-shared-page.md).

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
