---
type: Ticket
title: "The skill"
description: "Builds the skill inside the binary and the command skill."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["13"]
x-ikarita-milestone: "M2"
tags: [ikarita, build, m2]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-14T21:53:33+09:00" }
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

Built on `feat/step-15-skill`. The text is `skill/SKILL.md`, with the
tokens `{{NAME}}` and `{{VERSION}}`; the binary includes it and gives
it, byte for byte, as the text of `15` (a unit test compares the two).
`ikarita skill` installs it in the default targets or in `--dir`, with
the steps of `15` (the mark in `metadata`, a temporary file and a
rename, never through a link, never over a foreign file), and `--print`
and `--json`. `map` prints the note `skill-outdated`. The tests are "The
tests of the skill" of `10e`, the help, the usage errors and the
messages of `skill`. The rules where the spec was silent are in `10c`.

The lead decided two points: `Uses` is no longer a fixed word of `10e`
(the text of `15` does not quote it), and the test of the commands
checks `ikarita open` from step 17, as for the help (`10e`, item 2).

The review of the lead found three safety defects, now fixed test first
(`15`, `16d`): the read of a `SKILL.md` opens it one time with no follow
and no wait and reads at most 64 KiB; the header is parsed with the event
parser, with no anchor, no alias and a depth of at most 64; a new file
takes the path by a hard link, and an update renames only over the bytes
that the tool read.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
