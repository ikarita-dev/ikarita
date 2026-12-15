---
type: Audit
title: "Verification of the repairs of the audit of M2 — 2026-12-15"
description: "An independent verification at commit f75eb68 of the repairs of findings 3, 9, 10, 11, 12, 18, 19 and 22 of the audit of milestone M2, and of the place checks: seven findings repaired, one partly repaired with a new major point (the line for the pre-commit framework cannot run), and three new minor ways for a wrong route to pass the place checks."
tags: [ikarita, audit, m2]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:20:00+09:00" }
---

This is the report of a verification of the repairs of the audit of
milestone M2 ([Audit of milestone M2](/audit/2026-12-15-m2-audit.md)) and
of the place checks of the map. It was made at commit `f75eb68` of
`development` by an independent auditor that could only read the
repository. It repaired nothing.

# How the verification was done

- Each repaired finding was tried again with the real programs where
  they could run: the pre-commit framework 4.7.0 and lefthook 2.3.3 for
  finding 3, a build like a release for finding 10, and real git
  repositories made for each case.
- The place checks (`crates/core/src/places/checks.rs` and
  `checks/words.rs`) were read and then given wrong routes by a probe
  program outside the repository, to find a wrong route that passes.
- The suites of freshness and of the commands ran three times each, to
  find flaky tests.

# The repairs of M2

## Finding 3: partly repaired, with a new major point

With the pre-commit framework 4.7.0 and lefthook 2.3.3, the tool and the
manager no longer move the hooks of each other: the fight is gone.

**New major point: the line for the pre-commit framework cannot run.**
The line that `hooks-missing` gives for `.pre-commit-config.yaml` was
added as the skill says (`entry: |` with the line, `language: system`),
and `check` accepted it. But each commit then failed with
`ikarita....Failed - exit code: 1 Executable 'if' not found`, and git
made no commit. The framework splits `entry` into words and runs no
shell, so the line `if … fi` cannot run there. This breaks D73: the hook
never stops a commit.

- Where: `docs/spec/11b-freshness-setup.md` (the text of the warning),
  `skill/SKILL.md` (the bullet on the line of a hook manager),
  `src/setup/manager.rs` (`calls`). The test
  `tests/freshness/check_hooks.rs` only checked that `check` accepts the
  item; it never ran the framework.
- Proposal: for the pre-commit framework, give a full hook item
  (`language: system`, `pass_filenames: false`, `always_run: true`,
  `entry: sh -c` with the line as its argument), for each of the four
  stages, and a test that runs the real framework.

## Finding 9: repaired

A `reference-transaction` hook that makes `index.lock` gives the right
message, with no double period, and the repair that it names works.

## Finding 10: repaired

With a build like a release, only the line of the version changes in
`HEAD`; an unstaged edit of the CI job file stays unstaged; a
cherry-pick does the same; `git commit <paths>` leaves the index clean.

## Finding 12: repaired (by reading)

Docker was not available, so this was checked by reading: each test
that uses the modes 555 or 000 has the guard for the user root.

## Finding 18: repaired

The entry of the `PATH` is kept, also when it is a link into a folder of
a package manager (a cellar). Six runs with two binaries in turn made no
new installation. After the old folder was removed, a commit still
updated the map.

## Finding 22: repaired

The skill names the start of each line that an agent may act on, with
its fixed repair. A file name with a line break stays inside one line
`foreign-file`. A low risk stays: the paths in the lines are not quoted,
so an agent can misread which file a line names.

## Finding 19: repaired

A commit and a true merge with no tool on the `PATH` each print one line
of a missing tool. A fast-forward and a cherry-pick print none: `11b`
says so (a replaced pick with no tool gives no message; only CI finds
the old map). The steps of the README to remove the hooks by hand were
followed: only the own hooks of the person stay and run, the git setting
is as before the installation, `.git` keeps no trace of ikarita except
the history of the reflog, and only `docs/ikarita/.gitattributes` stays.

## Finding 11: repaired

After a replaced merge, both `ORIG_HEAD` and `HEAD@{2}` undo it. After a
replaced cherry-pick or revert, `HEAD@{2}` undoes it. The texts name
`ORIG_HEAD` only for a merge, which is correct.

# The place checks

The place checks cover rules 2 to 5 of
[The places: lines](/spec/08b-places-lines.md) and the rule of the
words of `12b` and `12c`, on both examples, at each level, with and
without the compared map. Three new minor ways let a wrong route pass.

## 1. Minor: a route through its own end box passes

The check accepts a Down line that starts on the top of its `from` box,
and rule 3 of `08b` excludes only the boxes "that are not one of its
ends". Counter-example: `M338 30L338 136L338 136L338 173`, from the top
of box `a` straight down through `a` to box `b`, gives no problem.
Proposal: no point of a route inside its end boxes either, except at
its end points; correct the text of rule 3 of `08b`.

## 2. Minor: sampling misses a box

The check takes 24 samples on each segment, so a long segment can step
over a box. Counter-example:
`M212.2 126L370 126L370 4926L370 300L93.2 300L93.2 323` crosses box `d`
(y from 330 to 426) two times and gives no problem. Proposal: an exact
intersection of each segment with each rectangle, instead of samples.

## 3. Minor: a Right line is not tied to its boxes in y

For a Right line the check tests only x and that both ends have the same
y. Counter-example: `M234 -500L261 -500`, with its arrow at y −500, far
above both boxes, gives no problem. Proposal: the y of the start inside
the box `from`, and the y of the arrow inside the box `to`.

# Flaky tests

The suite of freshness (118 tests) and the suite of the commands (126
tests) each ran three times. No test failed.
