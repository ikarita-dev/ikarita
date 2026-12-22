---
type: Audit
title: "December 2026 audit progress"
description: "Work in order, evidence, branches and the next step of the external audit."
tags: [ikarita, audit, progress]
---

# Audit of version 0.1.0-alpha.16

The base is `development` at `50d43b17`. Only documentation changed
after tag `v0.1.0-alpha.16`. All notes and reports use the branch
`audit/2026-12-reports`. One pull request will collect them after both
phases. Each fix and each prototype starts from the base.

## Work in order

| Step | State | Item and evidence |
| --- | --- | --- |
| 1a | Done | [Plan](2026-12-notes/1a-control-plan.md), [CLI](2026-12-notes/1a-cli.md) and [page](2026-12-notes/1a-page.md). |
| 1b | Done | [Reader, child and path checks](2026-12-notes/1b-readers.md) in `a0ac1282`. |
| 1c | Done | [Git](2026-12-notes/1c-git.md) in `8d05494f` and [page and local server](2026-12-notes/1c-page.md) in `2413ebc5`. |
| 1d | Running | Check sharing, the service, dependencies and workflows. |
| 1e | Not started | Measure the CLI, page time and memory on real apps. |
| 1f | Not started | Verify each finding, fix it where possible and report. |
| 2a | Not started | Select public apps and make maps of all the apps. |
| 2b | Not started | Ask one reader for each map to answer nine questions. |
| 2c | Not started | Have a different reader check each answer against code. |
| 2d | Not started | Count the causes and select the changes to try. |
| 2e | Not started | Make one prototype for each change. |
| 2f | Not started | Write the design report and rank the changes. |
| 3 | Not started | Write the owner report and check the pull requests. |

## Current step

The three private source copies are separate from this repository.
All map writes use disposable copies. The security work covers documented
controls and defensive checks. It excludes new vulnerability searches,
attack proofs and tests against live services.

The review of 1a covered commits `545c207e`, `0dc6b6d7` and `14129e27`.
The self-map check passed for 454 files. All three browser engines
started. The page size tests passed without a change to a limit.

The reader and command checks had no failure. The note identifies
the conditional returns and the three manual tests that did not run.

The git checks ran on 2.56.1 and 2.31.8. The note records the changes
to the test PATH and the early returns. The browser run had 617 passes
and eight specified skips. The three speed tests of the page ran in
Chromium. All five CLI speed tests with git 2.31.8 passed.

Next, check the local share service, the share commands, the
dependencies and the release controls. Compare the two checks of the
page size in 1e.
No stop for a usage limit.
