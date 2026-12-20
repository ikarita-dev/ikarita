---
type: Handoff
title: "Handoff — the pause of 2026-12-20"
description: "Where the work on ikarita stopped before the holidays, what is on development and not released, the first design item when the work resumes, the open questions and how the work is done."
tags: [ikarita, handoff]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T02:10:07+09:00" }
---

# Handoff — the pause of 2026-12-20

Read this first when the work resumes. Then read the
[brief](/brief.md) (the four questions), the [build map](/build/map.md)
and the newest entries of the [log](/log.md).

## 1. State at the pause

- **Published:** `0.1.0-alpha.15` (2026-12-20), tag `v0.1.0-alpha.15` on
  `cdf8d0f3`. Thirteen crates on crates.io, the GitHub Release with the
  four archives, the view and the site on `https://ikarita.dev`.
- **Ruby is complete:** releases A, B and C (specs `27a` to `27e`) are in
  `0.1.0-alpha.13`, `0.1.0-alpha.14` and `0.1.0-alpha.15`. Issue #8 is
  closed.
- **Branches:** only `main`, `development` and `research/map-prototype`.
  `research/map-prototype` is kept on purpose, to compare the first
  prototype with the product; never delete it.
- **CI:** green on `development`. The speed tests have their own test
  binary and run alone (D495); their limit in the debug build is 15 s
  (D496). The slowest runner (macOS Intel) takes about 4 to 6.5 s.

## 2. On `development`, not released

Nothing. The release `0.1.0-alpha.16` is published (2026-12-21, run
50653384769): the site, the thirteen crates and the GitHub Release. It
carries:

- **D497:** `open` says when the committed map in `docs/ikarita/` was made
  by an older ikarita: the note `map-older` in the terminal (the same note
  as `check`), one line in the legend and a small dot on the button
  Legend. A shared page never shows them. `open` stays read-only: it
  never runs `map` by itself (the owner decided this on 2026-12-20).
- **D495, D496:** the speed tests (no change for users).
- The confirmation of the decisions of the night of 2026-12-19
  (D444 to D451, D460, D470 to D482, D490, D495).
- **D499:** `https://ikarita.dev` has a white ground and a flat look; the
  stage of each page of a map has a grid of dots, and the group frames
  are soft panels.

Open after the release: the owner checks the site in production, then
the branch `proto/site-style` is deleted. Issue #20 (the dot background
in the app) waits for the end of the holidays. The browser setup has a
flaky start of `wrangler dev` (see the log of 2026-12-21).

## 3. First design item: each piece that makes the app

The owner's rule (2026-12-20): **the map shows each piece that makes the
running app, not only its code.** It leaves out what does not run in the
app and what a person does not need to understand it.

| On the map | Not on the map |
| --- | --- |
| The code, as today | Tests |
| **Content that the code reads**, for example a `content/` folder of MDX lessons that the website shows at `/learn/…`: one box for the folder with a short summary (how many files, of what kind, where the website shows them), and a line from each part that reads it | Developer scripts (`scripts/`, seeds, migrations) |
| **Static files that the website serves**, for example `public/` with fonts, pictures and text files: one box with a summary | Built output, third-party code (`node_modules/`, `vendor/`) |

The example that started it: a Next.js app whose `lib/content.ts` reads
`path.join(process.cwd(), "content")`, a folder of about 100 MDX and
Markdown lessons. The lessons are what the users read, but the map shows
neither the folder nor the line to it.

**Open question for the owner:** `docs/` (documentation for the people
who work on the code). The lead recommends to keep it off the map,
because it does not change what the app does.

**How to start:** a spec (where the rule lives: the readers of `19b` and
`27a`, the static folder of D333), then pictures for the owner (ink
theme only), then the build by a worker after the owner's yes.

## 4. Other open items

- **Languages:** PHP (issue #9), then Python (issue #10). Each starts with
  a spec that the owner accepts, and tests on real projects.
- **Open issues:** #11 (a copied third-party library in a static folder is
  shown as a website), #17 (no line for a call to an address held in a
  configuration variable), #18 (keep the facts that the readers read and
  drop today), #19 (test the component files on real Vue, Nuxt and Svelte
  repositories).
- **Sizes:** the page `example-fleet` is 284 800 of 285 000 bytes; it
  needs room before its next change. The page script and style in mode
  `local` are 172 783 of 180 000 bytes.
- **Known points of the map from the Ruby tests:** dense model folders,
  a long list of entry points on the card of a Rails app, no phone layout
  of the map.
- **D331** (the zoom stays when the card opens): the owner asked for an
  explanation; it is still owed.
- **`cargo package` warns** "ignoring test … not included in the
  published package" for each of the eight test binaries. This is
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
