---
type: Handoff
title: "Handoff — the state of 2026-12-24"
description: "The state of the work on ikarita: the published version, the release that is prepared, the branches with work on them, what is in build, the open items and how the work is done."
tags: [ikarita, handoff]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T13:34:52+09:00" }
---

# Handoff — the state of 2026-12-24

Read this first when the work resumes. Then read the
[brief](/brief.md) (the four questions), the [build map](/build/map.md)
and the newest entries of the [log](/log.md).

## 1. State

- **Published:** `0.1.0-alpha.21` (2026-12-24), tag `v0.1.0-alpha.21` on
  `b2738dca`. Fourteen crates on crates.io, the GitHub Release with the
  four archives, the view and the site on `https://ikarita.dev`.
- **Also published:** `0.1.0-alpha.22` (2026-12-24, run 51487132155), tag
  `v0.1.0-alpha.22` on `674512d4`. **Prepared, not published:**
  `0.1.0-alpha.23`, `0.1.0-alpha.24` and `0.1.0-alpha.25` (section 2).
- **Ruby, PHP and Python are complete as planned.** Ruby (issue #8, closed):
  `0.1.0-alpha.13` to `0.1.0-alpha.15`. PHP (issue #9, closed):
  `0.1.0-alpha.20` to `0.1.0-alpha.22`. Python (issue #10): `0.1.0-alpha.23`
  to `0.1.0-alpha.25`; it closes when `0.1.0-alpha.25` is published.
- **Branches that stay:** `main`, `development` and
  `research/map-prototype`. The last one is kept on purpose, to compare
  the first prototype with the product; never delete it.
- **Branches with work on them:** `release/0.1.0-alpha.25` (section 2), and
  the branches of the audit (below). `feat/description-file`, `chore/ci-macos-and-prompt` and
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

## 2. The last releases

- **`0.1.0-alpha.25`** (prepared on `release/0.1.0-alpha.25`, not
  published): release C of the Python reader
  ([32g](/spec/32g-python-jobs-addresses.md)), the last one: the schedules of
  Celery beat, APScheduler and Airflow, the services by address, the content
  folders and model files, the notebooks, and the dashed line from a website
  to the app beside it that answers, in each language (D708). With Rust, the
  site shows `cargo install` first (D711). No new crate. Issue #10 closes
  when it is published.
- **`0.1.0-alpha.24`** (prepared on `release/0.1.0-alpha.24`, not
  published): release B of the Python reader
  ([32f](/spec/32f-python-routes-commands.md)): the routes of Django and its
  REST framework, FastAPI and Flask, the templates, the commands and the
  tools of an MCP server. The map finds all 855 routes of open-webui, all
  179 of healthchecks and all 98 tools of mcp-atlassian. A badge is never
  cut (D677). No new crate.
- **`0.1.0-alpha.23`** (prepared on `release/0.1.0-alpha.23`, not
  published): release A of the Python reader
  ([32a](/spec/32a-python-reader.md) to
  [32e](/spec/32e-python-examples.md)): the Django, FastAPI and Flask apps,
  packages and scripts, their imports, descriptions, services, database
  engine and static folders; and the install by an agent
  ([30b](/spec/30b-agent-install.md)): the line to paste, `setup.md` and the
  sitemap. **It adds the fifteenth crate, `ikarita-reader-python`,** which
  needs a first publish by hand, with a token for `ikarita-model` and
  `ikarita-reader-python`, then its trusted publisher (`16b`, "A new
  crate").
- **`0.1.0-alpha.22`** (run 51487132155): release C of the PHP reader
  ([31f](/spec/31f-php-jobs-addresses.md), D580 to D584 and D656 to D659):
  the schedules of Laravel and Symfony, the services by address, the
  content folders and the calls of the JavaScript. A Rails route with a part
  that is not fixed shows with `…`. No new crate. Issue #9 is
  closed.
- **`0.1.0-alpha.21`** (run 51471196311): release B of the PHP reader
  ([31e](/spec/31e-php-routes-views.md)): the routes of Laravel, Symfony
  and CakePHP, the views and the commands. BookStack, wallabag and Passbolt
  publish their API routes, and the map finds all 154.
- **`0.1.0-alpha.20`** (run 51458292181): release A of the PHP reader
  ([31a](/spec/31a-php-reader.md) to [31d](/spec/31d-php-examples.md)): the
  apps, their parts, the class lines, the services, the database engine and
  the static folder. It added the fourteenth crate, `ikarita-reader-php`.
- **`0.1.0-alpha.19`** (run 51378677051): the descriptions outside the code
  ([29a](/spec/29a-description-file.md) to
  [29c](/spec/29c-description-file-page.md)).

The map data is format 8 and the snapshot is version 10 (D575). A share of
an older version opens with the view of its version (D84). The records are
in [ticket 21](/build/tickets/21-release.md). The owner gave the lead the
open decisions and the publication of each finished release until release C
of the Python reader is published (2026-12-24). There is no Windows and no
Homebrew yet.

## 3. Next: each piece that makes the app

The owner's rule (2026-12-20): **the map shows each piece that makes the
running app, not only its code.** It leaves out what does not run in the
app and what a person does not need to understand it.

The plan of the owner of 2026-12-23 (PHP, then Python) is built. Next:

1. **Release B of the content folders and the static folders:** Go, Rust
   and the source folder of a Wrangler file (D510).
2. **A command `ikarita uninstall`** (section 4). It needs a spec first.

## 4. Other open items

- **A command `ikarita uninstall`** (the owner, 2026-12-23): the steps by hand are too many. It needs a spec first. It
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
  script and style in mode `local` are 177 764 of 180 000 bytes.
- **Edit in the map when an agent opened it.** An agent runs `ikarita open`
  with no terminal, or with `--json`, so there is no local server, and the
  card has no `Edit` (23b, 29c). The person must run `ikarita open` in a
  terminal.
- **`useSWR` is no request name of JavaScript** (22a). In khoj, 11 calls of
  the website have no line for this reason (32g).
- **The head of a frame cuts a long name.**
- **Homebrew and Windows:** there is no formula and no version for Windows
  yet.
- **The branches of the audit** (section 1) wait for a review.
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
