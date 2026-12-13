---
type: Ticket
title: "share and unshare"
description: "Builds the commands share and unshare against the share service."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["19"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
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

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
