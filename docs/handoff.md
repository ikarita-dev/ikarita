---
type: Handoff
title: "Handoff — the state of 2026-12-23"
description: "The state of the work on ikarita: the published version, the release that is prepared, the branches with work on them, what is in build, the open items and how the work is done."
tags: [ikarita, handoff]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T18:49:17+09:00" }
---

# Handoff — the state of 2026-12-23

Read this first when the work resumes. Then read the
[brief](/brief.md) (the four questions), the [build map](/build/map.md)
and the newest entries of the [log](/log.md).

## 1. State

- **Published:** `0.1.0-alpha.17` (2026-12-23), tag `v0.1.0-alpha.17` on
  `20aa701d`. Thirteen crates on crates.io, the GitHub Release with the
  four archives, the view and the site on `https://ikarita.dev`.
- **Ruby is complete:** releases A, B and C (specs `27a` to `27e`) are in
  `0.1.0-alpha.13`, `0.1.0-alpha.14` and `0.1.0-alpha.15`. Issue #8 is
  closed.
- **Branches that stay:** `main`, `development` and
  `research/map-prototype`. The last one is kept on purpose, to compare
  the first prototype with the product; never delete it.
- **Branches with work on them:** `feat/folders-a` and `docs/description-file-spec` (section 3), and the
  branches of the audit (below).
- **The audit of December** runs on its own branches. Its reports are on
  `audit/2026-12-reports`. Its repairs are on `fix/fleet-size-check`
  (pull request 21, open), `fix/browser-service-ports` and
  `perf/reuse-map-lines`. Nothing of the audit is on `development` yet.
  Keep these branches.
- **CI:** the speed tests have their own test binary and run alone
  (D495); their limit in the debug build is 15 s (D496). The slowest
  runner (macOS Intel) takes about 4 to 6.5 s. The browser setup has a
  flaky start of `wrangler dev` (see the log of 2026-12-21); its repair
  is on `fix/browser-service-ports`.

## 2. The release `0.1.0-alpha.17`

It is published (2026-12-23, run 51293281077): the site, the thirteen
crates and the GitHub Release. It carries the smooth start
([30a](/spec/30a-smooth-start.md), D530 to D540): a person or an agent
goes from nothing to a map with no Rust toolchain.

- The install script `curl -fsSL https://ikarita.dev/install.sh | sh`,
  which checks the SHA-256 of the download.
- `cargo binstall ikarita@<version>`.
- The page for agents, `https://ikarita.dev/llms.txt`.
- The prompt for an agent, on the home page and in the guide.
- The section "Show the map to the person" of the skill.

The binaries are for macOS and Linux, on arm64 and x86-64. There is no
Windows and no Homebrew yet.

The record of the release is in
[ticket 21](/build/tickets/21-release.md); no new crate.

## 3. In build: each piece that makes the app

The owner's rule (2026-12-20): **the map shows each piece that makes the
running app, not only its code.** It leaves out what does not run in the
app and what a person does not need to understand it.

- **The folders (spec 28), release A, are built and wait for their
  release.** They are on the branch `feat/folders-a`, which holds
  `development` with `0.1.0-alpha.17`. One box shows a folder of content
  that the code reads, and one box shows the static folder that a website
  serves ([28a](/spec/28a-content-and-static-folders.md),
  [28b](/spec/28b-content-and-static-work.md), D500 to D512). Release A
  covers JavaScript, TypeScript and Ruby. The owner accepted the pictures.
- **Open for the owner:** the rows D541 to D545, and one question: does a
  change of the code that only reads a content folder mark the folder as
  "may be affected"? Today it does, as for each data store.
- **At the release of the folders:** the map data is format 6 and the
  snapshot is version 8, so the views of `0.1.0-alpha.17` and before refuse
  them. Raise the version first, then make the new view with
  `cargo xtask view`. The view of `0.1.0-alpha.17` never changes (D84).
- **Release B of the folders** (Go, Rust, the source folder of a Wrangler
  file) comes later on its own branch.
- **The description file (spec 29) comes after the folders.** It is only
  a spec, on the branch `docs/description-file-spec` (`29a`, `29b` and
  `29c`).

## 4. Other open items

- **Languages:** PHP (issue #9), then Python (issue #10). Each starts with
  a spec that the owner accepts, and tests on real projects.
- **Open issues:** #11 (a copied third-party library in a static folder is
  shown as a website), #17 (no line for a call to an address held in a
  configuration variable), #18 (keep the facts that the readers read and
  drop today), #19 (test the component files on real Vue, Nuxt and Svelte
  repositories), #20 (polish the grid of dots; it waits for the end of the
  holidays).
- **Sizes:** the page `example-fleet` is 283 480 of 285 000 bytes with the folders. The
  page script and style in mode `local` are 176 526 of 180 000 bytes.
- **Known points of the map from the Ruby tests:** dense model folders,
  a long list of entry points on the card of a Rails app, no phone layout
  of the map.
- **D331** (the zoom stays when the card opens): the owner asked for an
  explanation; it is still owed.
- **`cargo package` warns** "ignoring test … not included in the
  published package" for each of the nine test binaries. This is
  expected: the package leaves the tests out on purpose. It does not fail
  CI.

## 5. How the work is done

- The owner decides; the lead (an agent) plans, reviews and reports, and
  writes no product code; workers (agents) write the code on a branch
  `feat/…`, `fix/…` or `docs/…` from `development`.
- Each new rule is a row in [decisions](/decisions.md); a row that the
  lead decided alone says so until the owner confirms it.
- Pictures for the owner use the ink theme only.
- Before a commit or a merge, the binary of the branch comes first in
  `PATH` in the same command, so the hooks write the map with the code of
  the branch.
- Releases are small, one by one. No push of `main`, no tag and no
  release without the owner's yes. The owner approves the environment
  `release` in GitHub (two times for each release).
- Merged branches are deleted only with the owner's yes; `main` and
  `development` are never deleted.
