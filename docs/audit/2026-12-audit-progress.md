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
| 1d | Done | [Share and service](2026-12-notes/1d-share.md) in `2fa4b2e5`, [dependencies and release](2026-12-notes/1d-supply.md) in `439f447b`. |
| 1e | Done | The seven items below cover the CLI and the browser on all stacks. |
| 1f | Running | Check each repair before its pull request, then report. |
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

All 71 share and service tests passed. The dependency check passed
with five warnings about duplicate versions. The nine action pins
matched their tags. Actionlint 1.7.9 with ShellCheck 0.11.0 passed on
both workflows. ShellCheck passed on the release scripts. The local
package step verified all 13 published crates.

The [first browser job](https://github.com/ikarita-dev/ikarita/actions/runs/50651205142/job/156292941251)
confirms the start failure in the handoff. The service setup still
releases a port before Wrangler can bind it. Include this in 1f.

The full baseline `cargo xtask ci` passed. The test harnesses reported
1,761 passes and five ignored tests. `ikarita check` passed for 454 files.

| Item of 1e | State | Evidence or next step |
| --- | --- | --- |
| Size | Done | [Rust and browser checks](2026-12-notes/1e-size.md) in `1dda7ae9`. Fix F1 in 1f. |
| CLI | Done | [140 commands on 14 apps](2026-12-notes/1e-cli.md) in `31e0894a`. Each repeat preserved bytes and file times. |
| Speed | Done | [Five debug tests and 50 release maps](2026-12-notes/1e-speed.md) in `4bd9bb64`. |
| Inputs | Done | [14 clean comparisons](2026-12-notes/1e-inputs.md) in `d84c116c`. |
| Page | Done | [28 positions and the line drawing proof](2026-12-notes/1e-page.md) in `26403a11`. |
| Ruby | Done | [Second sample and parser profile](2026-12-notes/1e-ruby.md) in `47a6cf90`. The target computer differs. |

| Item of 1f | State | Branch and next step |
| --- | --- | --- |
| F1 | Running | `fix/fleet-size-check`. Test `27f934d0` showed both one-byte overruns. [PR 21](https://github.com/ikarita-dev/ikarita/pull/21) at `6daef553` passed local checks. Check its CI. |
| F2 | Running | `fix/browser-service-ports`. [Start failure](2026-12-notes/1e-browser-start.md) in `012d2e5a`. Test `049f5c95` showed three port selections and one log. At `32d61c81` all five setup tests and two real starts pass. Check all gates. |
| F3 | Running | `perf/reuse-map-lines`. Test `6a65d184` showed zero retained groups. At `0601f633` all 12 motion and line tests pass. Check the times and all gates. |
| Report | Not started | Link the repairs, measurements, risks and limits. |

See the [test repairs](2026-12-notes/1f-test-repairs.md) in
`2f76de3d` and `5a02898c`, and the
[drawing comparisons](2026-12-notes/1f-drawings.md) in `eb59614e`.

Each test failed on its branch before the repair. The three builds
produced the same map files and snapshot data on all 14 apps, apart
from the generation time. F1 and F2 have the same release binary as
the base. The counter of F1 agrees with a separate count on all 14
pages and the fleet example. For F2 a system with only the loopback
interface ran the real test service. After restart all 14 maps opened
in all three engines and all 14 short links gave HTTP 410.

For F3 the check with reduced motion found the same SVG, tabs and
position text for 6,290 pictures on the examples and 280 pictures on
the apps. A separate check with motion showed why a fixed wait can
give a picture during a fade. Check the times in separate groups.

The first full local browser process of F2 stopped with signal 15
after 116 reported passes. It gave no test failure and no final result.
The test service stopped during cleanup. A new full browser run uses
the same commit and options. No stop for a usage limit.
