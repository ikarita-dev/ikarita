---
type: Ticket
title: "The compared point and the age of a description"
description: "Builds the looks, the compared point of the change view and the age of each description."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["14"]
x-ikarita-milestone: "M3"
tags: [ikarita, build, m3]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T11:10:53+09:00" }
---

## Question

Build the compared point of the change view (the looks, the default rule,
`--since`, the export and the cache) and the age of each description.

This is step 16 of [the build order](/spec/16c-build-order.md), in
milestone M3 of [the build map](/build/map.md).

## Spec files

- [The change view: now, the looks and the compared point](/spec/13a-compared-point.md) (`13a`)
- [The change view: the age of a description, and the snapshot](/spec/13b-description-age.md) (`13b`)

## Blocked by

- [Freshness](/build/tickets/14-freshness.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- tests with real git repositories: the looks (through the library
  function that `open` calls to record a look), the default rule after a
  commit, a merge and a rebase, `--since`, the export of a tree with a
  filter and with Git LFS, the cache, an old tree that cannot be read; the
  age of each description, a description that is not committed, the time
  limit of a git call.

## Expected files

None named in `16c`.

## Answer

Built on `feat/step-16-compared-point`. The module `history` of the
crate `ikarita` is the library that `open` and `share` call: `History`
gives the changes that are not committed, the compared point (`--since`,
else the default rule), the record of a look (the one function that
`open` calls, and that the tests call), the map of a commit from its
exported tree or from the cache, the age of each description, both made
at the same time, and the cleanup of the temporary folders. It gives the
words of `13a` and `13b`, and the values `compared` and `ages` of a
snapshot. The new git calls are typed functions of `ikarita-git` in
`history.rs` (decision of the lead: an addition only, for the audit of
M2): each path is literal, never an option and never pathspec magic, and
no git setting of the person (`log.showSignature`, `color.ui`,
`diff.interHunkContext`, `status.renames` and others) changes the output
that the tool reads. The tests use real git repositories: the looks, the
default rule after a commit, a merge and a rebase, `--since`, the export
with a filter and with Git LFS, the cache, an old tree that cannot be
read, the ages, a description that is not committed, the time limit, and
hostile file names. The rules where the spec was silent are in `13a`
and `13b`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
