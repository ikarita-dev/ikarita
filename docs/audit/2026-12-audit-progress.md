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
| 1b | Running | Check the reader, parse child and path controls. |
| 1c | Not started | Check git, the page and the local server. |
| 1d | Not started | Check sharing, the service, dependencies and workflows. |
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

Next, check the existing reader, parse child and path tests. Compare
the results with the plan. Then check git and the local page.
No stop for a usage limit.
