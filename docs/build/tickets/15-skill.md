---
type: Ticket
title: "The skill"
description: "Builds the skill inside the binary and the command skill."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["13"]
x-ikarita-milestone: "M2"
tags: [ikarita, build, m2]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the skill that is inside the binary, and the command `skill` that
writes it.

This is step 15 of [the build order](/spec/16c-build-order.md), in
milestone M2 of [the build map](/build/map.md).

## Spec files

- [The skill](/spec/15-skill.md) (`15`)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md) (`10c`)

## Blocked by

- [git, map and check](/build/tickets/13-git-map-check.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- "The tests of the skill" of [`10e`](/spec/10e-commands-tests.md).

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
