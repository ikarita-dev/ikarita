---
type: Map
title: "Build map — ikarita v0"
description: "The index of the build of ikarita v0: the destination, the milestones, the branches, the roles and the rules of the work; the steps are tickets in the tickets directory."
tags: [ikarita, wayfinder, map, build]
generated: { by: "claude-code/claude-opus-5-6", at: "2027-01-01T01:44:52+09:00" }
---

## Destination

**ikarita v0, released as version 0.1.0**, built from the spec in
`/spec/`. The spec starts with [the overview](/spec/01a-overview.md).
The order of the work is [the build order](/spec/16c-build-order.md): 22
steps, each one a ticket in `/build/tickets/`. Step 22 comes after step
18 and before step 19 (D163).

## Notes

- **Start from.** The spec. Its decisions are settled; do not reopen them
  without the owner. The words are in [The words](/spec/01b-words.md).
- **Tracker convention.** The map and its tickets are OKF concepts in this
  bundle. The map is `type: Map`. A ticket is `type: Ticket` in
  `/build/tickets/NN-<slug>.md`, with `x-wayfinder-type: task`,
  `x-wayfinder-status` (`open`, `claimed`, `resolved`, `out-of-scope`),
  `x-wayfinder-blocked-by: ["NN"]` and `x-ikarita-milestone` in its
  frontmatter, not in body lines. In OKF v0.3 the key `status` has a
  different meaning, so a ticket does not use it. A ticket is unblocked
  when every ticket in `x-wayfinder-blocked-by` is `resolved`. The
  frontier is the tickets that are `open` and unblocked; the lowest number
  goes first. To resolve a ticket, append the answer under `## Answer`,
  set `x-wayfinder-status: resolved`, and add one line to "Decisions so
  far" below.
- **Milestones.** Five milestones. Each one ends with something that the
  owner can try.
  - **M1 — map and check** (steps 1–13). ikarita maps a repository and CI
    checks the map. From step 13 on, ikarita maps its own repository
    (D151).
  - **M2 — always current** (steps 14–15). The hooks, the CI job file and
    the skill.
  - **M3 — the picture** (steps 16–17). The compared point, the age of a
    description, the interactive page and `open`.
  - **M4 — sharing** (steps 18, 22, 19 and 20). The lock, the parse in a
    child process, the share service, `share` and `unshare`.
  - **M5 — the release** (step 21). Version 0.1.0.
- **Branches.** Each milestone has one branch `feat/mN-<name>` from
  `development`: `feat/m1-map-and-check`, `feat/m2-always-current`,
  `feat/m3-the-picture`, `feat/m4-sharing`, `feat/m5-release`. Each step
  has one branch `feat/step-NN-<name>` from its milestone branch. A step
  branch is merged into its milestone branch after the lead's review. The
  milestone branch is merged into `development` after the owner's
  approval: one approval for each milestone. `main` follows
  `development`.
- **Roles.**
  - The **owner** decides. The owner tries the tool at the end of each
    milestone and approves the milestone.
  - The **lead** acts as CTO. It plans, gives the work to the workers and
    reviews it. It writes no code.
  - **Build workers** write the code, test first.
  - **Two review workers** check each step: one checks the rules of the
    code, one checks the result against the spec.
- **A conflict in the spec.** When a step finds that two spec files do not
  agree, the step stops. The lead takes the question to the owner. The
  owner's decision goes into [the decisions](/decisions.md) and into the
  spec, and then the step continues.
- **Pace.** At most two steps are in work at the same time.
- **Done.** A step is done when each check of the step passes in CI, the
  earlier checks still pass, and the rules of the code of
  [the repository](/spec/16a-repository.md) hold: no file over 350 lines,
  clippy with no warning, the name in one place
  ([the build order](/spec/16c-build-order.md)).
- **No comparison in M2.** The owner postponed the trial of the software
  factory (2026-12-14): M2 uses the same method as M1.
- **Record.** Add a line to [log.md](/log.md) for each resolved ticket and
  for each approved milestone.
- **Dates.** The date of the last change of a file is
  `generated: { by, at }` on one line, with the time of Japan (`+09:00`).
- **Public repository.** The repository is public. Do not write private
  facts of the owner into a file.

- **After v0.** The steps of the later releases continue the numbers, with
  the same rules: [step 23](/build/tickets/23-js-reader.md) is the
  TypeScript and JavaScript reader of `0.1.0-alpha.5`, and
  [step 24](/build/tickets/24-folder-map.md) is the folder map of
  `0.1.0-alpha.6` (released), and
  [step 25](/build/tickets/25-services-and-jobs.md) is the services,
  databases and jobs of `0.1.0-alpha.7` (released), and
  [step 26](/build/tickets/26-addresses-and-pages.md) is the addresses,
  the website calls and the pages of frameworks of `0.1.0-alpha.8`
  (released; slice 9 moved to `0.1.0-alpha.9`). The first work of
  `0.1.0-alpha.9` is the size of the view (D335 to D339); the second work
  is "descriptions are part of the work": the block of `AGENTS.md`, the
  lines of the commit and the rule of `ikarita check` on the descriptions
  of the changed parts (D340 to D344). Both are built, with the line
  `Version:` of the legend (D345), and `0.1.0-alpha.9` is released.
  Slice 9 of step 26 (the Wrangler variables, D329) is not in
  `0.1.0-alpha.9`. `0.1.0-alpha.10` is the description templates
  (`23a`, `23b`, D346 to D360 and D391 to D396): it is built, and its
  release is prepared. `0.1.0-alpha.11` is the Rust gaps #7, #14, #15
  and #16 (`24a`, D361 to D369): it is built, and its release is
  prepared. `0.1.0-alpha.12` is the component files of Vue, Svelte and
  Astro and the pages of Nuxt (issue #12, `25a`, `25b`, D376 to D387 and
  D397 to D399): it is built, and its release is prepared.
  `0.1.0-alpha.13` is Ruby release A (issue #8, `27a` to `27d`, D400 to
  D413 and D423 to D443): it is built, and its release is prepared, with
  the new crate `ikarita-reader-ruby`; it is released.
  `0.1.0-alpha.14` is Ruby release B (`27e`, D414 to D417 and D444 to
  D451): it is released. `0.1.0-alpha.15` is Ruby release C (`27e`,
  D418 to D421 and D470 to D482): it is released, with no new crate.
  `0.1.0-alpha.16` is the note of an older committed map in `open`
  (D497) and the grid of dots of the map and the new look of the site
  (D499): it is released, with no new crate. `0.1.0-alpha.17` is the
  smooth start (`30a`, D530 to D540): the install script, cargo binstall,
  `llms.txt`, the prompt for an agent and the section of the skill that
  shows the map: it is released, with no new crate. `0.1.0-alpha.18` is
  release A of the content folders and the static folders (`28a`, `28b`,
  D500 to D512 and D541 to D546), for JavaScript, TypeScript and Ruby,
  with map data format 6 and snapshot 8: it is released, with no new
  crate. `0.1.0-alpha.19` is the descriptions outside the code (`29a`,
  `29b`, `29c`, D513 to D527, D547 to D549 and D590 to D596) and the new
  prompt for an agent (D551), with map data format 7 and snapshot 9: it is
  released, with no new crate. `0.1.0-alpha.20` is release A of the PHP
  reader (issue #9, `31a` to `31d`, D552 to D575 and D597 to D608), with
  map data format 8 and snapshot 10: it is released, with the new crate
  `ikarita-reader-php`.
  `0.1.0-alpha.21` is release B of the PHP reader (`31e`, D576 to D579 and
  D650 to D655), with the same map data format 8 and snapshot 10: it is
  released, with no new crate.
  `0.1.0-alpha.22` is release C of the PHP reader (`31f`, D580 to D584 and
  D656 to D659), the last one of issue #9, with the same map data format 8
  and snapshot 10: it is released, with no new crate.
  `0.1.0-alpha.23` is release A of the Python reader (issue #10, `32a` to
  `32e`, D610 to D640 and D660 to D667) and the install by an agent (`30b`,
  D690 to D699), with the same map data format 8 and snapshot 10: it is
  released, with the new crate `ikarita-reader-python`.
  `0.1.0-alpha.24` is release B of the Python reader (`32f`, D630 to D634
  and D668 to D678), with the same map data format 8 and snapshot 10: it is
  released, with no new crate.
  `0.1.0-alpha.25` is release C of the Python reader (`32g`, D635 to D639,
  D679 and D700 to D710), the last one of issue #10, and `cargo install`
  first with Rust (D711), with the same map data format 8 and snapshot 10:
  it is released, with no new crate.
  `0.1.0-alpha.26` is release B of the content folders and the static
  folders (`28a`, D713 to D719) and the routes of CakePHP with
  `:controller` and `:action` (`31e`, D730 to D736), with the same map data
  format 8 and snapshot 10: it is released, with no new crate.
  `0.1.0-alpha.27` is the releases A and B of the new map (`33a`, `33b`,
  D740 to D759 and D770 to D784) and the faster Python reader (`32e`), with
  map data format 9 and snapshot 12: it is released, with no new crate.
  `0.1.0-alpha.28` is release C of the new map, the addresses to check for
  CakePHP and Laravel (`33a`, `33b`, D785 to D794), and the text of a file in
  the map (`34a`, D810 to D815), with map data format 9 and snapshot 13: it is
  released, with no new crate.
  `0.1.0-alpha.29` is the way of one address for CakePHP and Laravel (`35a`,
  D850 to D857), the clear picture of the impact (`12b`, `12c`, D840 to D843),
  the map of a Go app with an old `go` (`05a`, D858, D859) and the facts of the
  Rust reader with the complete addresses of Axum (`33d`, D839), with map data
  format 9 and snapshot 14: it is released, with no new crate.
  `0.1.0-alpha.30` is the path of a request and the addresses to check for Rust
  with Axum and for Go (`33c`, `33d`, `33e`, D830 to D849, D860 to D875), and the
  way of an address from each card (`35a`, D890 to D893), with map data format 9
  and snapshot 15: it is released, with no new crate.
  `0.1.0-alpha.31` is the path of a request for Rails, the names of the tables and
  the words of the services for CakePHP and Laravel, and the repair of the Ruby
  reader (`33f`, `27a`, D881 to D889, D894 to D897), with map data format 9 and
  snapshot 16: it is released, with no new crate.
  `0.1.0-alpha.32` is the way of one address for Rust with Axum (`35b`, D900 to
  D906), the first picture when several Apps answer (`33f`, D909) and a faster first
  picture (`12g`), with map data format 9 and snapshot 17: it is released, with no
  new crate.
  `0.1.0-alpha.33` is where and why the code changed: the commits with their reason
  in the view Change of the local page, and rule 4 for agents (`36a`, D930 to D939),
  with map data format 9 and snapshot 17: it is released, with no new crate.
  `0.1.0-alpha.34` is the path of a request and the addresses to check for Next.js,
  and the new home page (`33g`, `14e`, D910 to D929, D940 to D942), with map data
  format 10 and snapshot 18: it is released, with no new crate.
  `0.1.0-alpha.35` is what an address does now that it did not do before, and the
  place that makes a table (`36b`, D960 to D968), with the commit that `ikarita map`
  suggests (`10b`, D970): it is released, with no new crate.
  `0.1.0-alpha.36` is the addresses to check for Rails and one closed row for the
  approximate addresses of each framework (`33h`, D950 to D959), with snapshot 19: it is
  released, with no new crate.
  `0.1.0-alpha.37` is the card of a table with its columns, a query to copy and the
  tables that point to it (`36b`, D969, D972, D973), for Rust with SQL, and a map of a
  commit that does not copy the media of the repository (`13a`, D971): it is released,
  with no new crate.
  `0.1.0-alpha.38` is a page that opens before the dates of the descriptions are ready
  (`13b`, D974), the open folder of the helpers of a Next.js app (`33g`, D975 to D978), and
  the descriptions that stay while a file cannot be read (`29a`, D985): it is released, with
  no new crate.
  `0.1.0-alpha.39` is follow one address for Next.js (`35c`, D990 to D1000), with snapshot 20:
  it is released, with no new crate.
  `0.1.0-alpha.40` is a map for each repository with Rust, with no `cargo`, and one broken
  manifest that takes only its own parts from the map (`04a`, D986, D1010 to D1014): it is
  released, with no new crate.
  `0.1.0-alpha.41` is the right addresses of a Rust app with Axum (`33d`, D1018, D1019): it is
  released, with no new crate, and with the new guide.
  `0.1.0-alpha.42` is the right checks of a Rails app (`33h`, D1030, D1031), only repairs: it is
  released, with no new crate.
  `0.1.0-alpha.43` is the list of the commits in the map that an agent opens, and the secret address
  of the local server (`23c`, D1021 to D1023): it is released, with no new crate.
  `0.1.0-alpha.44` is the addresses of the Livewire components of a Laravel app (`33b`, D1060 to
  D1063): it is released, with no new crate.
  `0.1.0-alpha.45` is the first picture that starts at the main file of the routes, with true numbers
  of URLs (`33b`, `33c`, D1070 to D1074): it is released, with no new crate.
  `0.1.0-alpha.46` is the comment in a pull request (`37a`, `37b`, D1040 to D1057): it is released, with
  no new crate.
  `0.1.0-alpha.47` is a card that folds, a button that follows the URL of a page, and a legend that is
  easy to close (`12e`, `35a`, `12c`, D1075 to D1077): it is released, with no new crate.
  `0.1.0-alpha.48` is the first picture of a repository with several programs, and the inside of a folder
  of a Next.js or Rails app (`33i`, `33j`, D1086 to D1089, D1096 to D1099): it is released, with no new crate.
  `0.1.0-alpha.49` is the speed of a commit and of `open` in a large repository, and the signature of the
  kept files (`03e`, `09a`, `13a`, `13b`, D1090 to D1092, D1100, D1101, D1103 to D1108): it is released, with
  no new crate.
  `0.1.0-alpha.50` repairs the read of Next.js and React files that the parser refused (`19a`, `22c`, D1109,
  D1110), and shows the description in the card again (`12e`, D1112): it is released, with no new crate.
  `0.1.0-alpha.51` opens a file with a click on a place of a card, and on a shared map on GitHub (`34a`, `12e`,
  D1111): it is released, with no new crate.
  `0.1.0-alpha.52` opens each name of a file or a folder in a card (`12e`, `34a`, D1113, D1114): it is released,
  with no new crate.
  `0.1.0-alpha.53` gives the page a layout for a phone, and the button of a folder leads to the folder (`12h`,
  `12e`, D1115 to D1120): it is released, with no new crate.
  `0.1.0-alpha.54` gives the comment of a pull request a link to the map, and the change stands out in the view
  Change (`37a`, `37b`, `38a`, D1121 to D1126): it is released, with no new crate.
  `0.1.0-alpha.55` gives the site its Docs (`39a`, D1127 to D1129): it is released, with no new crate.
  `0.1.0-alpha.56` says what is missing for the own app and proves the table of the frameworks (`39b`, D1130 to D1132): it was never published, because its first picture was too slow in CI (D1143). All of it is in `0.1.0-alpha.57`.
  `0.1.0-alpha.57` gives a word to routes and tables that are missing, a menu to the site on a phone, and a faster first picture (`39d`, `39a`, `12g`, D1133 to D1138, D1142), and has all of `0.1.0-alpha.56`: it is released, with no new crate.
  `0.1.0-alpha.58` follows a request in a FastAPI app with SQL text (`33k`, D1139, D1144 to D1146): it is released, with no new crate.
  `0.1.0-alpha.59` reads the tables of SQLAlchemy and SQLModel (`33l`, D1147 to D1153): it was never published, because the speed test gave no valid result in CI (D1170). All of it is in `0.1.0-alpha.60`.
  `0.1.0-alpha.60` follows a request in a Django app (`33m`, D1154 to D1168), and has all of `0.1.0-alpha.59`: it is released, with no new crate.
  `0.1.0-alpha.61` makes an address in a card the link (`12e`, `35a`, `12h`, D1171): it is released, with no new crate.
  `0.1.0-alpha.62` repairs the click on a box in Impact and puts the helpers in two columns (`33c`, `12h`, D1172 to D1174): it is released, with no new crate.
  `0.1.0-alpha.63` is the inside of a folder of a CakePHP app (`33i`, D1175, D1176): it is released, with no new crate.
  `0.1.0-alpha.64` is the inside of a folder of a Rust app (`33i`, D1177 to D1179): it is released, with no new crate.
  `0.1.0-alpha.65` is the inside of a package of a Go app and the repair of apps that got no map (`33i`, D1180 to D1185, D1187): it is released, with no new crate.
  `0.1.0-alpha.66` is the inside of a folder of a Laravel app, and the phone (`33i`, `33b`, `12h`, D1186, D1188 to D1190): it is released, with no new crate.
  `0.1.0-alpha.67` is the inside of a folder of a FastAPI or a Django app, and the place of the schedules (`33i`, D1191, D1192): it is released, with no new crate.

## Decisions so far

<!-- one line per resolved ticket: the ticket title as a link, then a one-line gist -->

- [The workspace](/build/tickets/01-workspace.md): the Cargo workspace, the rules of the code as tasks of `xtask`, `deny.toml` and the CI jobs `lint` and `test`; small corrections of `16a`, `16b` and `16d`.
- [The model](/build/tickets/02-model.md): the types of the map data, their JSON form, order and checks, the stable names and the types of the reader boundary; one sort rule in `03a`.
- [The command runner](/build/tickets/03-command-runner.md): `cargo metadata` and `go list` only, with fixed arguments and environment, in their own process group with a time limit; corrections of `03e`, `03a` and `16d`.
- [The core: from the facts to the map data](/build/tickets/04-core-map-data.md): the run of the readers, the check, the merge, the descriptions, the files and hashes of each part and the map data; the root package has a library target.
- [The Go reader](/build/tickets/07-go-reader.md): Go modules, packages, descriptions, imports and tags from `go list -e -find` and `tree-sitter`; 12 examples.
- [The Rust reader: crates and modules](/build/tickets/05-rust-reader-crates-modules.md): crates, outputs, tags, the module tree, descriptions and files; safe on hostile input; 13 examples.
- [The Rust reader: relations](/build/tickets/06-rust-reader-relations.md): Cargo dependencies, `use` lines and paths, binding names; `example-shop`; linear on hostile input, with limits of depth before the parse.
- [The Wrangler reader and the join](/build/tickets/08-wrangler-reader-and-join.md): data stores from TOML and JSONC with an own safe parser, and the join of binding names to data stores; 15 examples.
- [The patterns](/build/tickets/09-patterns.md): nine entry-point patterns with a budget each; the complete expected maps of `example-shop` and `example-fleet`.
- [Levels, change and impact](/build/tickets/10-levels-change-impact.md): the levels and lines, the neighbours, the change between two maps and the reference impact walk; the change of `example-shop` matches `07f`.
- [The places](/build/tickets/11-places.md): rows, frame and routes of each level; the worked examples of `08b` byte for byte; examples run in a temporary copy.
- [The pages of the committed map](/build/tickets/12-committed-map-pages.md): each page of `docs/ikarita/` in memory, byte for byte as `09d` and `09e`; collision-free file names.
- [git, map and check](/build/tickets/13-git-map-check.md): `ikarita map` and `ikarita check` work on a real repository, safe against links, signals and foreign files; the map of this repository is committed (D151). Milestone M1 is complete.
- [Freshness](/build/tickets/14-freshness.md): the git hooks and their installation at the first `ikarita map`, `ikarita hook`, the CI job file, the replacement of a commit and the repair of a conflict; a hook never blocks a commit by mistake and never loses work.
- [The skill](/build/tickets/15-skill.md): `ikarita skill` writes the skill for coding agents, safe against hostile files, links, races and file systems with no hard links. Milestone M2 is complete.
- [The compared point and the age of a description](/build/tickets/16-compared-point-description-age.md): the looks, the compared point, the map of a commit with its cache, and the age of each description, as a library for `ikarita open`; no git setting of the person and no hostile file name changes what the tool reads.
- [The interactive page and open](/build/tickets/17-interactive-page-and-open.md): `ikarita open` writes one page with the map, the three views, the tree, the card and the position, under a content policy, checked in Chromium, Firefox and WebKit. Milestone M3 is complete.
- [The parse in a child process](/build/tickets/22-parse-in-a-child-process.md): the Rust and Go readers parse in a child process that gives its memory back; a stop of a child loses only its files; a budget of 10 000 paths for each Rust file (D163). Eight hostile Rust files need 730 MB instead of 4 GB.
- [The lock](/build/tickets/18-lock.md): the layout `IKS1` and the lock of a snapshot (raw DEFLATE, AES-256-GCM, a new key and nonce), with one test vector that the tool and the view in each browser pass.
- [The share service](/build/tickets/19-share-service.md): one Worker in Rust with R2 that stores only locked bytes, with its limits, expiry, headers and the shared page, tested against `wrangler dev` and in three browsers (D164).
- [share and unshare](/build/tickets/20-share-and-unshare.md): `ikarita share` locks the snapshot of `open`, sends it and prints a link with the key after `#`; the delete token stays in a record that only the user can read; `ikarita unshare` deletes a share now. Milestone M4 is complete.
- [The TypeScript and JavaScript reader](/build/tickets/23-js-reader.md): packages and plain websites as Apps, their folders and files, the imports, and the line from a Worker to the website that it serves; two new crates, for the release `0.1.0-alpha.5`.

## Not yet specified

Each line is an issue in `/issues/`. Read the issues of a milestone at its start, and settle each one before the step that it names.

Nothing now: issues 03 and 04 are settled by D165 (03 accepted as a known limit, 04 fixed).

## Out of scope

- Everything in [After v0](/spec/17-after-v0.md).
