---
okf_version: "0.3"
title: ikarita design record
description: The design record of ikarita, a tool that draws an always-current map of the architecture of one Rust, Go, TypeScript, JavaScript, Ruby, PHP or Python repository. Use it for the decisions, the open questions and the words of the design.
license: MIT OR Apache-2.0
---

# ikarita — knowledge bundle

The design record for ikarita: an open-source tool that keeps a graphic,
always-current view of a codebase's architecture. This bundle is updated as the
design progresses. The tool is built and published as an alpha; the README of the
repository names the published version.

## Start here

* [Handoff](/handoff.md) - The state of the work: what is published, what is in work, what is next and the open questions. Read it first when the work resumes.
* [Initiatives of the lead](/initiatives.md) - What the lead chose to build with no question to the owner, why it helps, and how to take it back.
* [Brief](/brief.md) - The problem, the four questions ikarita answers, and the constraints. The shared understanding between the owner and the agent.
* [Decisions](/decisions.md) - The decisions the owner confirmed, with dates.
* [Glossary](/glossary.md) - The words ikarita uses for the things on its map.
* [Wayfinder map](/wayfinder/map.md) - The route to the spec: the open decisions as tickets, what is not yet specified, and what is out of scope.
* [Prior art](/prior-art.md) - The first list of existing tools. Superseded by the answer of ticket 01.

## Research

The research notes of the design, made before the spec. Each one answers an
open question of the wayfinder map.

* [Existing tools against the four questions](/research/existing-tools.md) - No existing tool answers all four questions for Rust and Go with no setup.
* [What can be extracted from a Rust repository](/research/rust-extraction.md) - What cargo metadata, parsing, rust-analyzer and rustdoc JSON each give.
* [What can be extracted from a Go repository](/research/go-extraction.md) - What the go command, parsing and a type-check each give.
* [Tools that can draw an interactive architecture view](/research/interactive-view-tools.md) - What GitHub markdown can show, and what one offline HTML file can do.

## Spec

* [ikarita v0 spec — overview](/spec/01a-overview.md) - The spec of ikarita v0, the destination of the wayfinder map. It starts with the overview, which lists each file of the spec in reading order. Status: draft.

## Build

* [Build map — ikarita v0](/build/map.md) - The index of the build of ikarita v0: the destination, the milestones, the branches, the roles and the rules of the work; the steps are tickets in the tickets directory.

## Prompts

* [Prompt of the external audit up to 0.1.0-alpha.15](/prompts/external-audit-2026-12.md) - One prompt for one autonomous session with one CTO: phase 1 audits security and performance and fixes what it proves; phase 2 audits the design against the goal, with a prototype for each improvement.
* [Prompt of the external audit of 0.1.0-alpha.67](/prompts/external-audit-2027-01.md) - One prompt for one agent session in the cloud: first security and its report, then performance and its report. The agent changes nothing and continues after a credit limit.

## Audits

* [Audit of milestone M1 — 2026-12-13](/audit/2026-12-13-m1-audit.md) - The findings of the audit of milestone M1 of ikarita (the commands map and check) at commit 8773adf, before the first publish: four critical, four major and ten minor findings, each with its proof and a proposal for the fix.
* [Audit of milestone M2 — 2026-12-15](/audit/2026-12-15-m2-audit.md) - The findings of the audit of milestone M2 of ikarita (freshness: the hooks, the replacement of a commit, the setup, the CI job file and the skill) at commit dddfa11: one blocker, five major and sixteen minor findings, each with its proof and a proposal for the fix.
* [Audit of milestone M3 (to slice 17b) — 2026-12-15](/audit/2026-12-15-m3-audit.md) - The findings of the audit of the work from dddfa11 to 513693a: step 16 and slices 17a and 17b of milestone M3, and a verification of the repairs of the audit of M2. Two major and four minor findings in M3, one new minor point in M2, each with its proof and a proposal for the fix.
* [Verification of the repairs of the audit of M2 — 2026-12-15](/audit/2026-12-15-m2-verification.md) - An independent verification at commit f75eb68 of the repairs of findings 3, 9, 10, 11, 12, 18, 19 and 22 of the audit of milestone M2, and of the place checks: seven findings repaired, one partly repaired with a new major point (the line for the pre-commit framework cannot run), and three new minor ways for a wrong route to pass the place checks.

## Issues

The known defects and limits, each with the milestone in which it was settled. All six are closed; each is kept so that nobody opens it again.

* [The parse in a child process (D156)](/issues/01-parse-in-a-child-process.md) - On macOS, a hostile repository made the tool use some gigabytes of memory. The readers now parse in a child process (D156, D163, ticket 22). Closed on 2026-12-15.
* [Many different paths in a hostile file make the facts add up](/issues/02-many-paths-in-a-hostile-file.md) - A hostile Rust file with a very large number of different paths made the reader keep one fact for each path. Settled with option 3: a budget of paths for each file and the child process (D163, ticket 22). Closed on 2026-12-15.
* [A very large flat function is refused](/issues/03-large-flat-function-is-refused.md) - The guard of the Rust reader refuses a file with about 20,000 match arms, 20,000 functions inside one function or 6,666 else-if branches, although it is not deeply nested. Accepted as a known limit (D165, option 1). Closed on 2026-12-16.
* [A submodule at Docs in another letter case is not seen](/issues/04-submodule-docs-in-another-letter-case.md) - On a disk that ignores the letter case, a submodule at Docs that is not checked out did not block the map: ikarita map wrote into its folder. Fixed with option 2 (D165): the gitlinks are compared with the map folders by the folder on the disk. Closed on 2026-12-16.
* [The error root-not-utf8 has no test on macOS](/issues/05-root-not-utf8-on-macos.md) - The test of a repository root whose name is not UTF-8 runs only on Linux. Closed with no work: macOS refuses such a name, and the code is the same on each system.
* [In CI, tests of the framed map fail in Firefox on Linux](/issues/06-firefox-wheel-in-a-frame.md) - The page zoom that Ctrl and the wheel change in one browser test passed to the next test. The fault was in the tests, not in the map. Each test now has a host name of its own. Closed on 2026-12-17, after the CI passed on Linux.

## History

See [log.md](/log.md).
