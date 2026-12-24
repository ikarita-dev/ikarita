---
type: Handoff
title: "Handoff — the state of 2026-12-24"
description: "The state of the work on ikarita: the published version, the release that is prepared, the branches with work on them, what is in build, the open items and how the work is done."
tags: [ikarita, handoff]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T08:02:54+09:00" }
---

# Handoff — the state of 2026-12-24

Read this first when the work resumes. Then read the
[brief](/brief.md) (the four questions), the [build map](/build/map.md)
and the newest entries of the [log](/log.md).

## 1. State

- **Published:** `0.1.0-alpha.19` (2026-12-24), tag `v0.1.0-alpha.19` on
  `f0aa92c1`. Thirteen crates on crates.io, the GitHub Release with the
  four archives, the view and the site on `https://ikarita.dev`.
- **Prepared, not published:** `0.1.0-alpha.20` (section 2).
- **Ruby is complete:** releases A, B and C (specs `27a` to `27e`) are in
  `0.1.0-alpha.13`, `0.1.0-alpha.14` and `0.1.0-alpha.15`. Issue #8 is
  closed.
- **Branches that stay:** `main`, `development` and
  `research/map-prototype`. The last one is kept on purpose, to compare
  the first prototype with the product; never delete it.
- **Branches with work on them:** `release/0.1.0-alpha.20` (section 2),
  `feat/php-b` and `feat/python-a` (section 3), and the branches of the
  audit (below). `feat/description-file`, `chore/ci-macos-and-prompt` and
  `release/0.1.0-alpha.19` are merged into `development`; delete them only
  with the owner's yes.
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

## 2. The release `0.1.0-alpha.20`

It is prepared on the branch `release/0.1.0-alpha.20`; nothing is
published. It carries release A of the PHP reader (issue #9,
[31a](/spec/31a-php-reader.md) to [31d](/spec/31d-php-examples.md), D552 to
D575 and D597 to D608):

- One box for each Laravel, Symfony or CakePHP app, each Composer package
  and each plain PHP website, with the words of the framework inside.
- An exact line for each class name, the descriptions, the services, the
  database engine (with a note when it is only a default) and the static
  folder.
- The JavaScript of a PHP app is inside its box, also for a Rails app that
  builds with Vite (D556, D604).
- Not yet: the routes, the views and the commands (release B), the
  schedules, the addresses and the content folders (release C). The hooks
  of WordPress are out of the plan.

**There is a new crate, `ikarita-reader-php`.** It needs a first publish by
hand, with a token for `ikarita-model`, `ikarita-jsonc` and
`ikarita-reader-php`, then its trusted publisher (`16b`, "A new crate").

The map data is format 8 and the snapshot is version 10 (D575). A share of
an older version opens with the view of its version (D84). The README says
what the update changes in a repository.

The release follows [ticket 21](/build/tickets/21-release.md). The owner
gave the lead the open decisions and the publication of each finished
release until the Python reader is published (2026-12-24).

The release before it, `0.1.0-alpha.19`, is the descriptions outside the
code ([29a](/spec/29a-description-file.md) to
[29c](/spec/29c-description-file-page.md)). There is no Windows and no
Homebrew yet.

## 2b. The release `0.1.0-alpha.21`

It is prepared on the branch `release/0.1.0-alpha.21`; nothing is
published. Its tag comes after `0.1.0-alpha.20` is published. It carries
release B of the PHP reader (issue #9, [31e](/spec/31e-php-routes-views.md),
D576 to D579 and D650 to D655):

- The routes of Laravel, Symfony and CakePHP, on the file of the controller
  that answers.
- The views that a file shows, and the names of the commands.
- The proof: BookStack, wallabag and Passbolt publish their API routes, and
  the map finds all 154.

There is no new crate, but the job `crates` needs the trusted publisher of
`ikarita-reader-php` from the release before it. The map data keeps format
8 and the snapshot version 10. The record is in
[ticket 21](/build/tickets/21-release.md).

## 3. Next: each piece that makes the app

The owner's rule (2026-12-20): **the map shows each piece that makes the
running app, not only its code.** It leaves out what does not run in the
app and what a person does not need to understand it.

The order of the next releases (the owner, 2026-12-23):

1. **PHP (issue #9), in three small releases** (specs `31a` to `31g`):
   release A is `0.1.0-alpha.20` (section 2). Release B, `0.1.0-alpha.21`,
   is prepared (section 2b): the routes, the views and the commands.
   Release C, `0.1.0-alpha.22`, is in build on `feat/php-c`: the schedules,
   the addresses and the content folders. Issue #9 stays open until
   release C.
2. **Python (issue #10).** Its release A is in build on `feat/python-a`.
3. **Release B of the content folders and the static folders:** Go, Rust
   and the source folder of a Wrangler file (D510).

## 4. Other open items

- **Languages:** PHP, then Python (section 3). Each starts with a spec
  that the owner accepts, and tests on real projects.
- **A command `ikarita uninstall`**, in a later release (the owner,
  2026-12-23): the steps by hand are too many. It needs a spec first. It
  removes from the computer the binary (of the install script or of
  cargo), the skill in `~/.claude/skills/ikarita` and
  `~/.agents/skills/ikarita`, the cache, and the record of the shares.
  The record holds what deletes a link early, so the command asks before
  it goes. It removes from a repository the hooks, the merge driver, the
  CI file, the block of `AGENTS.md` and `docs/ikarita/`.
- **Open issues:** #11 (a copied third-party library in a static folder is
  shown as a website), #17 (no line for a call to an address held in a
  configuration variable), #18 (keep the facts that the readers read and
  drop today), #19 (test the component files on real Vue, Nuxt and Svelte
  repositories), #20 (polish the grid of dots; it waits for the end of the
  holidays).
- **Sizes:** the page `example-fleet` is 283 421 of 285 000 bytes. The page
  script and style in mode `local` are 177 259 of 180 000 bytes.
- **Known points of the map from the Ruby tests:** dense model folders,
  a long list of entry points on the card of a Rails app, no phone layout
  of the map.
- **Dense pictures of a large folder**, in each language. The PHP tests
  show it best: in a public Laravel app, `app/Models` has 109 files and
  1 061 lines, and `app/` has 19 folders and 97 lines. The lines are right,
  but the picture is hard to read. Two ideas: in the impact view, draw only
  the parts that relate to the chosen part; in the structure view, fold what
  has no line to the rest, or start from the list for a large folder. This
  is work on the view, not on a reader.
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
