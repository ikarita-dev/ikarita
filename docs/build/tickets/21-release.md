---
type: Ticket
title: "The release"
description: "Builds the release workflow and the README, and releases ikarita v0 as version 0.1.0."
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"]
x-ikarita-milestone: "M5"
tags: [ikarita, build, m5]
generated: { by: "claude-code/claude-opus-5-6", at: "2027-01-01T01:44:52+09:00" }
---

## Question

Build `release.yml` and the sections of `README.md`, and check the release
from end to end in a fork. The release of version 0.1.0 follows the
owner's approval of M5.

This is step 21 of [the build order](/spec/16c-build-order.md), in
milestone M5 of [the build map](/build/map.md).

## Spec files

- [The repository of ikarita: the tests, the CI and the release](/spec/16b-tests-release.md) (`16b`)
- [The repository of ikarita: layout and rules of the code](/spec/16a-repository.md) (`16a`)

## Blocked by

- [The workspace](/build/tickets/01-workspace.md)
- [The model](/build/tickets/02-model.md)
- [The command runner](/build/tickets/03-command-runner.md)
- [The core: from the facts to the map data](/build/tickets/04-core-map-data.md)
- [The Rust reader: crates and modules](/build/tickets/05-rust-reader-crates-modules.md)
- [The Rust reader: relations](/build/tickets/06-rust-reader-relations.md)
- [The Go reader](/build/tickets/07-go-reader.md)
- [The Wrangler reader and the join](/build/tickets/08-wrangler-reader-and-join.md)
- [The patterns](/build/tickets/09-patterns.md)
- [Levels, change and impact](/build/tickets/10-levels-change-impact.md)
- [The places](/build/tickets/11-places.md)
- [The pages of the committed map](/build/tickets/12-committed-map-pages.md)
- [git, map and check](/build/tickets/13-git-map-check.md)
- [Freshness](/build/tickets/14-freshness.md)
- [The skill](/build/tickets/15-skill.md)
- [The compared point and the age of a description](/build/tickets/16-compared-point-description-age.md)
- [The interactive page and open](/build/tickets/17-interactive-page-and-open.md)
- [The lock](/build/tickets/18-lock.md)
- [The share service](/build/tickets/19-share-service.md)
- [share and unshare](/build/tickets/20-share-and-unshare.md)

## Open issues to settle first

Not tickets, so not in `x-wayfinder-blocked-by`. Both are settled by D165 (closed on 2026-12-16).

- [A very large flat function is refused](/issues/03-large-flat-function-is-refused.md): accepted as a known limit, in the README.
- [A submodule at Docs in another letter case is not seen](/issues/04-submodule-docs-in-another-letter-case.md): fixed.

## Acceptance

- `release.yml`, with the input `service`; the sections of `README.md`.

## Checks

- `release.yml` runs to the end on a tag of a test version in a fork, with
  a service of its own (the input `service`) and with `cargo publish
  --workspace --dry-run` in place of step 8; the four binaries run their
  smoke test. `cargo publish --workspace` needs a recent cargo: the
  builder verifies the minimum version of cargo for it and uses that
  version or a newer one in this check.

## Expected files

None named in `16c`.

## Answer

**The check in a fork passed on 2026-12-16**, with the version
`0.1.0-test.1` in the fork `adusingi/ikarita` (run 49714719815): the four
builds with their smoke tests, `SHA256SUMS` and the attestation, the
deploy to a `workers.dev` address and its check, the dry run of the
publish of the ten crates, and the GitHub Release of the fork. The
downloaded archives matched `SHA256SUMS` and the attestation, a changed
file was refused, and a share made with the deployed service opened in a
browser and was deleted. The first attempt stopped before the deploy:
GitHub had no free macOS arm64 runner for 15 minutes. "Re-run failed
jobs" was enough, and kept the good builds.

The default branch of the fork must have `release.yml`, or GitHub shows
no "Run workflow".

**The first real release is `0.1.0-alpha.2`, on 2026-12-16** (run
49725274420 in `ikarita-dev/ikarita`): each job passed, the ten crates are
on crates.io, and the GitHub Release has the four archives, `SHA256SUMS`
and the attestation. From the deploy of the service to the GitHub Release
it took 14 minutes; 12 of them were the wait for the second approval. The
release `0.1.0-alpha.3` followed on 2026-12-16 (run 49805300275): each
job passed, and its GitHub Release has the same files. The release
`0.1.0-alpha.4` followed on 2026-12-17 (run 49944582843): each job passed,
the ten crates are on crates.io, and its GitHub Release has the same files.
The release `0.1.0-alpha.5` followed on 2026-12-17 (run 50010856677):
the twelve crates are on crates.io, and its GitHub Release has the same
files. It is the first release with new crates, `ikarita-jsonc` and
`ikarita-reader-js`, so it used the steps of "A new crate" of
[16b](/spec/16b-tests-release.md). The approval of `crates` came before
the publish by hand: the job published `ikarita-model` and then failed
on `ikarita-jsonc` (403, "Trusted Publishing tokens do not support
creating new crates"). The owner then published the two new crates by
hand, added their trusted publishers and revoked the token, and the job
`crates`, run again, skipped the three crates on crates.io and published
the other nine. Since then the job `crates` checks, before its first
publish, that crates.io has each of the twelve crates: a new crate stops
the job with an error that names it and points to
`.github/release/publish-new-crates.sh` and "A new crate" of 16b, before
any crate is published.

The release `0.1.0-alpha.6` (the folder map, ticket 24) followed on
2026-12-18 (run 50083621312): each job passed, the twelve crates are on
crates.io, and its GitHub Release has the same files. It added no crate:
the list of `.github/release/publish-new-crates.sh` is empty, and the job
`crates` published the twelve crates with Trusted Publishing after its new
check found each of them in the sparse index. The tag is on fb930c04, where
the workflow `ci` passed for the push of `development` and of `main`.

The release `0.1.0-alpha.7` (the outside services, databases and jobs,
ticket 25) followed on 2026-12-18 (run 50196635878): each job passed, the
twelve crates are on crates.io, and its GitHub Release has the same files.
It added no crate: the list of `.github/release/publish-new-crates.sh` is
empty, and the job `crates` published the twelve crates with Trusted
Publishing. The tag is on 675d02b5, where the workflow `ci` passed for the
push of `development` and of `main`. The catalog of
`ikarita-model` is two data files, `catalog/targets.txt` and
`catalog/packages.txt`, that the code reads with `include_str!`.
`cargo package --list -p ikarita-model` has both, and the step
`cargo package` of `cargo xtask ci` builds each crate from its package.
The other crates with data files (`ikarita-view` with `files/`,
`ikarita-share` with `testdata/lock-vector.json`, `ikarita` with
`skill/SKILL.md`) also have each file in their package.

The release `0.1.0-alpha.8` (the addresses, the line from a website to
its API, the pages of frameworks and `Used for`, ticket 26) followed on
2026-12-18 (run 50228489608): each job passed, the twelve crates are on
crates.io, and its GitHub Release has the same files. It added no crate:
the list of `.github/release/publish-new-crates.sh` is empty, and the job
`crates` published the twelve crates with Trusted Publishing. The tag is
on d69ac5f5, where the workflow `ci` passed for the push of
`development` and of `main`. The catalog of
`ikarita-model` now has a third data file, `catalog/hosts.txt`;
`cargo package --list -p ikarita-model` has `catalog/hosts.txt`,
`catalog/targets.txt` and `catalog/packages.txt`. The other crates with
data files (`ikarita-view` with each file of `files/`, `ikarita-share`
with `testdata/lock-vector.json`, `ikarita` with `skill/SKILL.md`) also
have each file in their package.

The release `0.1.0-alpha.9` (the size of the view, D335 to D339;
descriptions are part of the work, D340 to D344; the line `Version:` of
the legend, D345) followed on 2026-12-18 (run 50273268014): each job
passed, the twelve crates are on crates.io, and its GitHub Release has
the same files. The first attempt stopped because the build for
`aarch64-apple-darwin` was cancelled before any step ran (no runner);
the second attempt of the failed jobs passed, and nothing was published
before it. It added no crate: the list of
`.github/release/publish-new-crates.sh` is empty, and the job `crates`
published the twelve crates with Trusted Publishing. The tag is on
575bcaac, where the workflow `ci` passed for the push of `development`
(run 50267095498) and of `main` (run 50273261923).
`cargo package --list -p ikarita-model` has the three files of the
catalog; `ikarita-view` has each file of `files/`, with the new
`files/js/lock.js` and `files/js/start.js`; `ikarita-share` has
`testdata/lock-vector.json` and `ikarita` has `skill/SKILL.md`. The view
of the service is now made from the file list of its own delivery
(D335): `cargo xtask view --check 0.1.0-alpha.9` passes, and so do the
steps of the CI job `view`, run here on the branch (the views of
`0.1.0-alpha.2` to `0.1.0-alpha.8` equal their tags). This release
changes what ikarita writes into a repository (the block of
`AGENTS.md`) and makes CI fail on a changed part with no description;
the README says both, how to turn off the block, how to make the rule a
warning, and what happens to a CI job file at the upgrade.

The release `0.1.0-alpha.10` (description templates and `ikarita.toml`,
D346 to D360 and D391 to D396; the local server of `open` and
`template` in a terminal; a file comment after the imports, D356 and
D396; the last line of `map` names the CI job file, D357) followed on 2026-12-19 (run 50421104684): each job passed, the twelve crates are on crates.io, and its GitHub Release has the same files. The tag is on d2aef9b5, where the workflow `ci` passed for the push of `main` (run 50418388803); the owner approved the environment `release` two times. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty, and the twelve crates
are the twelve of `0.1.0-alpha.9`, so the job `crates` published the
twelve with Trusted Publishing. `cargo package --list -p ikarita-view`
has each file of `files/`, with the new `files/template/template.css`
and `files/template/template.js` (the template view, which only the
local server sends, D391). `cargo xtask view --check 0.1.0-alpha.10`
passes; the views of `0.1.0-alpha.2` to `0.1.0-alpha.9` do not change.
The branch also has the fix of the local server that sets the serving
state before it prints "Stop with Ctrl+C." (a fault that CI saw on a
slow macOS runner). This release changes what ikarita writes into a
repository (`ikarita.toml`, after `ikarita template`) and what fails in
CI: before a template, a changed part with no description fails
nothing. The README says both.

The release `0.1.0-alpha.11` (the Rust gaps of `24a`, D361 to D369: the
Wrangler file of the Worker that its `main` names, #7; a binding name in
a string constant, #14; the routes of `worker::Router`, #15; a binary
part for each program of a crate with a library, #16) followed on 2026-12-19 (run 50431086124): each job passed, the twelve crates are on crates.io, and its GitHub Release has the same files. The tag is on f782b5fc, where the workflow `ci` passed for the push of `main` (run 50428859306); the owner approved the environment `release` two times. The branch first takes the release branch of
`0.1.0-alpha.10`. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty, and the twelve crates
are the twelve of `0.1.0-alpha.10`, so the job `crates` published the
twelve with Trusted Publishing. The new files of `ikarita-reader-rust`
and `ikarita-core` are all in `src/`, so `cargo package --list` has
them. `cargo xtask view --check 0.1.0-alpha.11` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.10` do not change. This release changes
no page code, no snapshot and no `format` (D368): the test of the older
shares gives a share of `0.1.0-alpha.10` the live map that
`0.1.0-alpha.10` made for its site, a snapshot 7 with no binary part.
The committed map of a repository with a Rust binary or a Worker router
gets new pages and lines at the upgrade. The README says what is new.

The release `0.1.0-alpha.12` (the component files of Vue, Svelte and
Astro and the pages of Nuxt, issue #12: `25a`, `25b`, D376 to D387 and
D397 to D399) followed on 2026-12-19 (run 50435119522): each job passed, the twelve crates are on crates.io, and its GitHub Release has the same files. The tag is on 9008c570, where the workflow `ci` passed for the push of `main` (run 50433401143); the owner approved the environment `release` two times. The branch first
takes the release branch of `0.1.0-alpha.11`. It adds no crate: the list
of `.github/release/publish-new-crates.sh` is empty, and the twelve
crates are the twelve of `0.1.0-alpha.11`, so the job `crates` published
the twelve with Trusted Publishing. The new files of
`ikarita-reader-js` are all in `src/`, so `cargo package --list` has
them. `cargo xtask view --check 0.1.0-alpha.12` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.11` do not change. The script and the
style of the shared page do not change, and the map data keeps format 4
and the snapshot 7 (D386): the test of the older shares gives a share of
`0.1.0-alpha.11` the live map that `0.1.0-alpha.11` made for its site, a
snapshot 7 with the binary part of `shop-admin`. The committed map of a
repository with `.vue`, `.svelte` or `.astro` files changes at the
upgrade, on purpose. The README says what is new.

The release `0.1.0-alpha.13` (Ruby release A: the Ruby reader, `27a` to
`27d`, D400 to D413 and D423 to D443) was followed on 2026-12-19 (run
50479241103), with the tag on 545a60ec (run 50474590058 of `ci`). The
job `crates` stopped first, as planned, because crates.io did not have
`ikarita-reader-ruby`; nothing was published then. The script published
`ikarita-model` and `ikarita-reader-ruby` by hand from a clean checkout
of the tag, and the second run of the job published the other eleven
crates; the owner approved the environment `release` two times. After the
release, `ikarita-reader-ruby` got its trusted publisher (`ikarita-dev/ikarita`,
`release.yml`, environment `release`), the same as `ikarita-reader-js`. It is the second
release with a new crate, `ikarita-reader-ruby`, so it uses the steps of
"A new crate" of [16b](/spec/16b-tests-release.md): the list of
`.github/release/publish-new-crates.sh` is
`ikarita-model ikarita-reader-ruby`, because the new crate needs
`ikarita-model` at the same version. The dry run of the script passes
(it says that `ikarita-model` is on crates.io without `0.1.0-alpha.13`
and that `ikarita-reader-ruby` is new; both crates package and build
from their packages), and so does `cargo publish --workspace --dry-run
--locked` for the thirteen crates. The job `crates` lists
`ikarita-reader-ruby` after `ikarita-reader-js` and before `ikarita`,
the one crate that needs it; it skips the two crates that the script
published, and publishes the other eleven with Trusted Publishing.
`cargo package --list -p ikarita-reader-ruby` has each file of `src/`.
`cargo xtask view --check 0.1.0-alpha.13` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.12` do not change. The map data is
format 5 (D412), so the view of `0.1.0-alpha.13` refuses a snapshot of
`0.1.0-alpha.12`: the test of the older shares gives a share of
`0.1.0-alpha.12` the live map that `0.1.0-alpha.12` made for its site (a
snapshot 7 with map data of format 4, the same as the one of
`0.1.0-alpha.11` except `made`), and it opens with the view of its
version. The committed map of a repository with Ruby code changes at
the upgrade, on purpose. The README says what is new.

The release `0.1.0-alpha.14` (Ruby release B: the routes, the views
and the associations of Rails, `27e`, D414 to D417 and D444 to D451) was
followed on 2026-12-20 (run 50509100987), with the tag on 7ada1446 (run
50507385586 of `ci`); each job passed. While the owner slept, the lead
approved the environment `release` two times, because the owner asked
for it, for this release and the next one only. The branch starts from the merge of
`feat/ruby-b` into `development`. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says
"nothing to publish"), and the thirteen crates are the thirteen of
`0.1.0-alpha.13`, so the job `crates` publishes the thirteen with
Trusted Publishing; `ikarita-reader-ruby` has its trusted publisher
since `0.1.0-alpha.13`. The new files of `ikarita-reader-ruby` are all in
`src/`, so `cargo package --list` has them. `cargo xtask view --check
0.1.0-alpha.14` passes; the views of `0.1.0-alpha.2` to `0.1.0-alpha.13`
do not change. The map data keeps format 5 and the snapshot 7: the test
of the older shares gives a share of `0.1.0-alpha.13` the live map that
`0.1.0-alpha.13` made for its site (kept as it was in
`snapshot-7-format-5.json`; the one of `0.1.0-alpha.14` differs only in
`made`), and it opens with the view of its version. The committed map
of a Rails app changes at the upgrade, on purpose. The README says what
is new.

The release `0.1.0-alpha.15` (Ruby release C: the jobs of the declared
schedules, the services by address in Ruby code, the import map and the
calls of the browser code of a Rails app, `27e`, D418 to D421 and D470
to D482) was followed on 2026-12-20 (run 50516273485), with the tag on
cdf8d0f3 (run 50514054861 of `ci`); each job passed. The first push of
`main` (136971f1) failed in `ci` because the speed test of Ruby took
32.6 s on macOS Intel; the speed tests now have their own test binary
(D495), and the second push passed. The lead approved the environment
`release` two times, as for `0.1.0-alpha.14`. The branch first takes
the release branch of `0.1.0-alpha.14` (a conflict in the log only). It
adds no crate: the list of `.github/release/publish-new-crates.sh` is
empty (its dry run says "nothing to publish"), and the thirteen crates
are the thirteen of `0.1.0-alpha.14`, so the job `crates` publishes the
thirteen with Trusted Publishing. The new files of `ikarita-reader-ruby`
and `ikarita-reader-js` are all in `src/`, so `cargo package --list` has
them. `cargo xtask view --check 0.1.0-alpha.15` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.14` do not change. The map data keeps
format 5 and the snapshot 7: the test of the older shares gives a share
of `0.1.0-alpha.14` the live map of `0.1.0-alpha.13`
(`snapshot-7-format-5.json`; the one of `0.1.0-alpha.14` differs only in
`made`), and it opens with the view of its version. The committed map
of a Rails app with schedule files, an import map, calls by address or
calls of its browser code changes at the upgrade, on purpose. The README
says what is new.

The release `0.1.0-alpha.16` (`open` says when the committed map is
older than the tool, D497; the grid of dots on the stage of each page of
a map, the soft group frames, and the white ground and flat look of the
site, D499; the speed tests, D495 and D496, with no change for users)
was followed on 2026-12-21 (run 50653384769), with the tag on bbfb8be6
(run 50651155675 of `ci`); each job passed. The lead approved the
environment `release` two times, because the owner asked for it for this
release only. The branch starts from the merge of
`feat/white-site` into `development`. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says
"nothing to publish"), and the thirteen crates are the thirteen of
`0.1.0-alpha.15`, so the job `crates` publishes the thirteen with
Trusted Publishing. `cargo xtask view --check 0.1.0-alpha.16` passes;
the views of `0.1.0-alpha.2` to `0.1.0-alpha.15` do not change. The map
data keeps format 5 and the snapshot 7: the test of the older shares
gives a share of `0.1.0-alpha.15` the live map of `0.1.0-alpha.13`
(`snapshot-7-format-5.json`; the one of `0.1.0-alpha.15` differs only in
`made`), and it opens with the view of its version. The committed map
of a repository changes only in its version at the upgrade. The README
says what is new. The first run of the job `browser` of `ci` on the
merge of the release into `development` (run 50651205142) failed
because `wrangler dev` did not start (`Address already in use`, the
socket of the inspector); the second run of the job passed.

The release `0.1.0-alpha.17` (the smooth start, `30a`, D530 to D540: the
install script, `cargo binstall`, `/llms.txt`, the prompt for an agent
and the section "Show the map to the person" of the skill) was followed
on 2026-12-23 (run 51293281077), with the tag on 20aa701d (run
51288831082 of `ci`); each job passed. The lead pushed the tag and
approved the environment `release` two times, because the owner asked for
it for this release only. After step 9 the public install script
installed `0.1.0-alpha.17` on macOS arm64, in a temporary folder;
`cargo binstall` was not run after the release. In the run 51283435547
of `ci` on `development`, the job `install (macos-15)` got no runner of
GitHub; the second run of the job passed. The branch starts from the merge of
`feat/smooth-start` into `development`. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says
"nothing to publish"), and the thirteen crates are the thirteen of
`0.1.0-alpha.16`, so the job `crates` publishes the thirteen with
Trusted Publishing. `cargo xtask view --check 0.1.0-alpha.17` passes;
the views of `0.1.0-alpha.2` to `0.1.0-alpha.16` do not change. The map
data keeps format 5 and the snapshot 7: the test of the older shares
gives a share of `0.1.0-alpha.16` the live map of `0.1.0-alpha.13`
(`snapshot-7-format-5.json`; the one of `0.1.0-alpha.16` differs only in
`made`), and it opens with the view of its version. The committed map
of a repository changes only in its version at the upgrade. The README
says what is new.

It is the first release whose site has `install.sh` and `llms.txt`:

- **The job `install` of `ci`** never uses the version of the commit. It
  runs the script of the commit with the version of the newest GitHub
  Release that is not a draft (`gh release list`). So on the push of the
  release commit, and until step 9 ends, it installs `0.1.0-alpha.16`.
  `gh release create` keeps the release a draft until each file is
  uploaded, so a run during step 9 does not find a release with no
  archives. After step 9 a new run installs `0.1.0-alpha.17`.
- **Step 7** compares `/site/install.sh` and `/site/llms.txt` with the
  commit, and `/install.sh` and `/llms.txt` must answer `200`. It does
  not run the script, because the archives come only at step 9.
- **Between step 6 and the end of step 9**, `install.sh` of the site
  names `0.1.0-alpha.17`, which has no archives yet, so it stops with the
  address and installs nothing. Approve step 8 soon after step 7.
- **After step 9**, check it by hand, in a temporary folder:
  `curl -fsSL https://ikarita.dev/install.sh | HOME=$(mktemp -d) sh`,
  and `cargo binstall ikarita@0.1.0-alpha.17 --dry-run`.

The release `0.1.0-alpha.18` (release A of the content folders and the
static folders, `28a` and `28b`, D500 to D512 and D541 to D546: one box
for each folder, `shown at`, and the changed files of a folder, for
JavaScript, TypeScript and Ruby) was followed on 2026-12-23 (run
51320148895), with the tag on 0db0ec8b (run 51313229145 of `ci`, third
attempt); each job passed. The lead pushed the tag and approved the
environment `release` two times, because the owner asked for it for this
release only. After step 9 the public install script installed
`0.1.0-alpha.18` on macOS arm64, in a temporary folder. In the runs of
`ci` on this day, GitHub often had no free runner for the jobs on
`macos-15`: the job is cancelled after 15 minutes with no step and the
message "not acquired by Runner"; `gh run rerun <id> --failed` runs it
again. The branch starts from the merge of `feat/folders-a` into
`development`.
It adds no crate: the list of `.github/release/publish-new-crates.sh` is
empty (its dry run says "nothing to publish"), and the thirteen crates
are the thirteen of `0.1.0-alpha.17`, so the job `crates` publishes the
thirteen with Trusted Publishing. `cargo xtask view --check
0.1.0-alpha.18` passes; the views of `0.1.0-alpha.2` to `0.1.0-alpha.17`
do not change. The map data has format 6 and the snapshot is version 8
(D543), so what was the same at the last releases is different here:

- **An older share.** A share of `0.1.0-alpha.17` holds a snapshot 7 with
  map data of format 5, and opens with the view of its version. The test
  of the older shares gives it the live map of `0.1.0-alpha.13`
  (`snapshot-7-format-5.json`; the one of `0.1.0-alpha.17` differs only in
  `made`). A real share that the published `0.1.0-alpha.17` sent to a
  local service with this commit also opened with its view.
- **The committed map of a repository** changes in more than its version
  at the update: one new page for each content folder and each static
  folder, the pages around them, and the first page. `check` of the new
  tool on the old map gives `map-older` and exit 1; `open` gives the same
  note and exit 0 (D497). The first `map` or commit raises the version,
  also in the CI job file and in `AGENTS.md`. Until then the CI job
  installs `0.1.0-alpha.17`, as its file says, and does not change. After
  it, `check` of `0.1.0-alpha.17` gives `tool-older` and exit 2. The
  README tells the user.
- **The cache of the compared map** has one folder for each version, and
  a file of format 5 in the folder of this version is made again (13a).

The release `0.1.0-alpha.19` (the descriptions outside the code, `29a` to
`29c`, D513 to D527, D547 to D549 and D590 to D596; the prompt for an
agent, D551) was followed on 2026-12-24 (run 51378677051), with the tag on
f0aa92c1 (run 51373908400 of `ci`); each job passed, the build of macOS
arm64 at the fourth attempt, because GitHub had no free runner. The lead
pushed the tag and approved the environment `release` two times: the owner
gave the lead this permission until the Python reader is published. After
step 9 the public install script installed `0.1.0-alpha.19` on macOS
arm64, in a temporary folder. The branch starts from the merge of `feat/description-file` into `development` (b12b110a).
It adds no crate: the list of `.github/release/publish-new-crates.sh` is
empty (its dry run says "nothing to publish"), and the thirteen crates
are the thirteen of `0.1.0-alpha.18`, so the job `crates` publishes the
thirteen with Trusted Publishing. `cargo xtask view --check
0.1.0-alpha.19` passes; the views of `0.1.0-alpha.2` to `0.1.0-alpha.18`
do not change. The map data has format 7 and the snapshot is version 9
(D548):

- **An older share.** A share of `0.1.0-alpha.18` holds a snapshot 8 with
  map data of format 6, and opens with the view of its version. The test
  of the older shares gives it the live map that `0.1.0-alpha.18` made for
  its site (`snapshot-8.json`). A real share that the published
  `0.1.0-alpha.18` sent to a local service with this commit also opened
  with its view.
- **A repository on `0.1.0-alpha.18`.** The published `0.1.0-alpha.18` made
  the map of `example-shop` with no `template`, and with `doc`, `plain` and
  `custom`. A release build of this commit then ran on each:
  - `check` on the old map gives the note of the older map and exit 1;
    `open` gives the same note and exit 0. The CI job still installs
    `0.1.0-alpha.18`, as its file says, until the new map is committed.
  - The first `map` changes the first page, the page of each part with no
    description ("No description yet." in place of "No description in the
    code.") and the pages that name such a part, then the CI job file and
    the block of `AGENTS.md`. It does not change `ikarita.toml`.
  - With `template` or `custom`, `map` and `check` print one note
    (`settings-key-old`). A comment of an older custom template keeps its
    words on the map.
  - A changed part with no description gave exit 1 with a template on
    `0.1.0-alpha.18`. It is now a warning and exit 0, also with the old
    keys (D594). The variable `IKARITA_DESCRIPTIONS=fail` still gives
    exit 1.
  - After the new map, `check` of `0.1.0-alpha.18` gives `tool-older` and
    exit 2. The README tells the user.

The release `0.1.0-alpha.20` (release A of the PHP reader, `31a` to `31d`,
D552 to D575 and D597 to D608) was followed on 2026-12-24 (run 51458292181),
with the tag on 03254066 (run 51454615097 of `ci`); each job passed. After
step 7 the lead published the three crates of the script with the token of
the owner, on a checkout of the tag, and added the trusted publisher of
`ikarita-reader-php` on crates.io. The public install script installed
`0.1.0-alpha.20` on macOS arm64. The branch starts from the merge of `feat/php-a` into `development`
(c026a578). It is a release with a new crate, `ikarita-reader-php`, the
fourteenth, so it uses the steps of "A new crate" of
[16b](/spec/16b-tests-release.md):

- **The list** of `.github/release/publish-new-crates.sh` is
  `ikarita-model ikarita-jsonc ikarita-reader-php`, in this order: the new
  crate needs the two others at the same version, and they need no crate
  of the tool. A list with no `ikarita-jsonc` would stop the publish of the
  new crate, because crates.io does not have `ikarita-jsonc` at this
  version before step 8.
- **The dry run** of the script passes: it says that the first two are on
  crates.io without `0.1.0-alpha.20` and that `ikarita-reader-php` is new,
  and the three crates build from their packages.
- **The job `crates`** has `ikarita-reader-php` after `ikarita-reader-ruby`
  and before `ikarita`. It skips the three crates of the script and
  publishes the other eleven with Trusted Publishing.
- **After the script,** the new crate gets its trusted publisher
  (`ikarita-dev/ikarita`, `release.yml`, environment `release`) and its
  other owners, as `ikarita-reader-ruby`; then the job runs again.

`cargo xtask view --check 0.1.0-alpha.20` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.19` do not change. The map data has format
8 and the snapshot is version 10 (D575):

- **An older share.** A share of `0.1.0-alpha.19` holds a snapshot 9 with
  map data of format 7, and opens with the view of its version. The test of
  the older shares gives it the live map that `0.1.0-alpha.19` made for its
  site (`snapshot-9.json`). A real share that the published
  `0.1.0-alpha.19` sent to a local service with this commit also opened
  with its view.
- **A repository on `0.1.0-alpha.19`.** The published `0.1.0-alpha.19` made
  the map of five examples, then a release build of this commit ran on
  each. `check` on the old map gives exit 1 and `open` exit 0, each with
  the note of the older map. After the new map, `check` of
  `0.1.0-alpha.19` gives exit 2.
  - `example-shop` (no PHP): only the version changes, in three files.
  - `php-laravel-shop`: the old first page said `PHP: 23 files`. The new
    map has 35 new pages, and 5 pages of the old JavaScript box go.
  - `php-symfony-desk` and `php-website-plain`: 20 and 9 new pages.
  - `ruby-rails-vite`: the pages of the JavaScript move into the box of the
    app (D604).
  - The description of a JavaScript file stays; its entry goes to the
    description file of the app. An entry of the old JavaScript box gives
    the warning `description-orphan`, and `describe --prune` removes it.

The release `0.1.0-alpha.21` (release B of the PHP reader, `31e`, D576 to
D579 and D650 to D655: the routes, the views and the commands) was followed
on 2026-12-24 (run 51471196311), with the tag on b2738dca (run 51467732904
of `ci`); each job passed, and the job `crates` published
`ikarita-reader-php` with Trusted Publishing. The public install script
installed `0.1.0-alpha.21` on macOS arm64. The branch starts from the merge of `feat/php-b`
into `development` (cc23c098). It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says "nothing
to publish"), and the fourteen crates are the fourteen of
`0.1.0-alpha.20`. So the job `crates` publishes the fourteen with Trusted
Publishing. **It needs the trusted publisher of `ikarita-reader-php`**,
which the release `0.1.0-alpha.20` adds after its publish by hand.
`cargo xtask view --check 0.1.0-alpha.21` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.20` do not change. The map data keeps
format 8 and the snapshot version 10:

- **An older share.** A share of `0.1.0-alpha.20` holds the same snapshot
  version, and opens with the view of its version. The test of the older
  shares gives it the live map that `0.1.0-alpha.20` made for its site
  (`snapshot-10.json`). A real share that a release build of the tag
  `v0.1.0-alpha.20` sent to a local service with this commit also opened
  with its view.
- **A repository on `0.1.0-alpha.20`.** A release build of the tag
  `v0.1.0-alpha.20` made the map of seven examples, then a release build of
  this commit ran on each. `check` on the old map gives exit 1 and `open`
  exit 0. After the new map, `check` of `0.1.0-alpha.20` gives exit 2.
  - `example-shop` and `ruby-rails-shop` (no PHP): only the version changes,
    in three files.
  - The five examples with PHP: no page comes or goes. `php-laravel-shop`
    changes 6 of 37 pages, `php-laravel-routes` 20 of 33,
    `php-symfony-routes` 17 of 19, `php-cakephp-routes` 26 of 30, and
    `php-website-plain` only its first page.
  - Two texts that `0.1.0-alpha.20` wrote in `php-laravel-routes` stay, and
    `describe --stale` names none.

The release `0.1.0-alpha.22` (release C of the PHP reader, `31f`, D580 to
D584 and D656 to D659: the schedules, the services by address, the content
folders and the calls of the JavaScript) was followed
on 2026-12-24 (run 51487132155), with the tag on 674512d4 (run 51481256089 of `ci`). The public
install script installed `0.1.0-alpha.22` on macOS arm64. The branch starts from the merge of `feat/php-c` into
`development` (fbbb6296). It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says "nothing
to publish"), and the job `crates` publishes the fourteen crates with
Trusted Publishing. `cargo xtask view --check 0.1.0-alpha.22` passes; the
views of `0.1.0-alpha.2` to `0.1.0-alpha.21` do not change. The map data
keeps format 8 and the snapshot version 10:

- **An older share.** The live map that `0.1.0-alpha.21` made for its site
  differs from the one of `0.1.0-alpha.20` only in `made`, so the test of
  the older shares gives both the same file (`snapshot-10.json`). A real
  share that the published `0.1.0-alpha.21` sent to a local service with
  this commit also opened with its view.
- **A repository on `0.1.0-alpha.21`.** The published binary of
  `0.1.0-alpha.21` made the map of each example of `testdata/examples/`
  that has a map (150), then a release build of this commit ran on each.
  - The examples with no PHP change only their version, except
    `ruby-rails-routes`, which gets the routes with `…` (D656).
  - New pages come only in five examples with PHP: 6 jobs in
    `php-laravel-schedule`, 3 in `php-symfony-schedule`, 5 services in
    `php-addresses`, 1 in `php-symfony-routes`, and 2 content folders in
    `content-laravel`. No page goes in any example.
  - In `php-laravel-schedule`, `open` on the old map gives exit 0, and
    `check` of `0.1.0-alpha.21` on the new map gives exit 2.

The release `0.1.0-alpha.23` (release A of the Python reader, `32a` to
`32e`, D610 to D640 and D660 to D667; the install by an agent, `30b`, D690
to D699) was followed
on 2026-12-24 (run 51509075709), with the tag on 77add30b (run 51502921671 of `ci`). The lead published
`ikarita-model` and `ikarita-reader-python` by hand and added the trusted
publisher of the new crate. The first CI run of `main` (66b9c60a) found a
`Copy` button that moved by 1 pixel on Linux (repaired in 77add30b); the
speed test then failed one time on a slow machine (D712). The public
install script installed `0.1.0-alpha.23` on macOS arm64. The branch starts from the
merge of `feat/agent-first-install` into `development` (9b2c2165). It is a
release with a new crate, `ikarita-reader-python`, the fifteenth, so it uses
the steps of "A new crate" of [16b](/spec/16b-tests-release.md):

- **The list** of `.github/release/publish-new-crates.sh` is
  `ikarita-model ikarita-reader-python`, and it is complete: the new crate
  needs only the model of the tool. The dry run passes: `ikarita-model` is
  on crates.io without `0.1.0-alpha.23`, `ikarita-reader-python` is new, and
  both build from their packages.
- **The job `crates`** has `ikarita-reader-python` after
  `ikarita-reader-php` and before `ikarita`. It skips the two crates of the
  script and publishes the other thirteen with Trusted Publishing.
- **After the script,** the new crate gets its trusted publisher
  (`ikarita-dev/ikarita`, `release.yml`, environment `release`) and its
  other owners; then the job runs again.

**The new files of the site.** `check-service.sh` checks `/setup.md` and
`/sitemap.xml` with the others; it passed against a local service (25 files,
14 pages). `setup.md` names `0.1.0-alpha.23`. Between step 6 and step 9 an
agent that follows `setup.md` finds no binary of this version, so do these
steps with no pause (16b, "The version of the site").

`cargo xtask view --check 0.1.0-alpha.23` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.22` do not change. The map data keeps format
8 and the snapshot version 10:

- **An older share.** The live map that `0.1.0-alpha.22` made for its site
  differs from the one of `0.1.0-alpha.20` only in `made`, so the test of
  the older shares gives both the same file (`snapshot-10.json`). A real
  share that a release build of the tag `v0.1.0-alpha.22` sent to a local
  service with this commit also opened with its view.
- **A repository on `0.1.0-alpha.22`.** A release build of the tag
  `v0.1.0-alpha.22` made the map of each example of `testdata/examples/`
  that it can read (153), then a release build of this commit ran on each.
  - The 150 examples with no Python change only their version.
  - `python-django-shop` (`Python: 28 files` before) gets 32 new pages,
    `python-fastapi-desk` 15 and `python-in-rust` 4. No page goes.
  - On the seven examples with only Python, `map` of `0.1.0-alpha.22`
    stopped with exit 2. Now it makes the map.
  - In a small test repository, a JavaScript app in the folder of a Flask
    app moved into the box of that app, and its descriptions stayed.
  - In `python-fastapi-desk`, `open` on the old map gives exit 0, and
    `check` of `0.1.0-alpha.22` on the new map gives exit 2.

The release `0.1.0-alpha.24` (release B of the Python reader, `32f`, D630 to
D634 and D668 to D678: the routes, the templates, the commands and the tools
of an MCP server; and a badge that is never cut, D677) was followed
on 2026-12-24 (run 51515937672), with the tag on 52fbc0f9 (run 51510472372 of `ci`). The macOS arm64
build waited about one hour for a runner. The public
install script installed `0.1.0-alpha.24` on macOS arm64. The branch starts from the merge of `feat/python-b`
into `development` (11c26868), and it has the repair of the width of a `Copy`
button from `release/0.1.0-alpha.23` (77add30b). It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says "nothing
to publish"), and the job `crates` publishes the fifteen crates with Trusted
Publishing. **It needs the trusted publisher of `ikarita-reader-python`**,
which the release `0.1.0-alpha.23` adds after its publish by hand.
`cargo xtask view --check 0.1.0-alpha.24` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.23` do not change. The map data keeps format
8 and the snapshot version 10:

- **An older share.** The live map that `0.1.0-alpha.23` made for its site
  differs from the one of `0.1.0-alpha.20` only in `made`, so the test of
  the older shares gives both the same file (`snapshot-10.json`). A real
  share that a release build of `0.1.0-alpha.23` (66b9c60a) sent to a local
  service with this commit also opened with its view.
- **A repository on `0.1.0-alpha.23`.** A release build of `0.1.0-alpha.23`
  (66b9c60a) made the map of each example of `testdata/examples/` that it
  can read (165), then a release build of this commit ran on each.
  - The 150 examples with no Python change only their version.
  - The 15 examples with Python change only the text of their pages: no page
    comes or goes.
  - In `python-django-routes`, `open` on the old map gives exit 0, `check` of
    `0.1.0-alpha.23` on the new map gives exit 2, and a text that
    `0.1.0-alpha.23` wrote stays, with no mark that the code changed.

The release `0.1.0-alpha.25` (release C of the Python reader, `32g`, D635 to
D639, D679 and D700 to D710: the schedules, the services by address, the
content and model files, the notebooks and the line from a website to the
app beside it; `cargo install` first with Rust, D711) was followed
on 2026-12-24 (run 51527679141), with the tag on c86dfbd9 (run 51524000336 of `ci`). In this CI run the
speed test of D712 gave 245 ms for the page on the normal machine, and
345 ms for the page that is 40 % slower. The public
install script installed `0.1.0-alpha.25` on macOS arm64. The branch starts from the merge of
`fix/binstall-note` into `development` (b84127a6), and it has the speed test
of D712 (9d2a9121). It adds no crate: the list
of `.github/release/publish-new-crates.sh` is empty (its dry run says
"nothing to publish"), and the job `crates` publishes the fifteen crates with
Trusted Publishing. `cargo xtask view --check 0.1.0-alpha.25` passes; the
views of `0.1.0-alpha.2` to `0.1.0-alpha.24` do not change. The map data
keeps format 8 and the snapshot version 10:

- **An older share.** The live map that `0.1.0-alpha.24` made for its site
  differs from the one of `0.1.0-alpha.20` only in `made`, so the test of
  the older shares gives both the same file (`snapshot-10.json`). A real
  share that a release build of `0.1.0-alpha.24` (52fbc0f9) sent to a local
  service with this commit also opened with its view.
- **A repository on `0.1.0-alpha.24`.** A release build of `0.1.0-alpha.24`
  (52fbc0f9) made the map of each example of `testdata/examples/` that it can
  read (172), then a release build of this commit ran on each.
  - The 150 examples with no Python change only their version. No example has
    a website beside an API in another language, so the new lines of D708 at
    an update show only in the two examples with FastAPI.
  - New pages come in 7 of the 22 examples with Python: jobs, services,
    content folders and notebooks. No page goes.
  - In `mixed-react-fastapi`, `open` on the old map gives exit 0, `check` of
    `0.1.0-alpha.24` on the new map gives exit 2, and a text that
    `0.1.0-alpha.24` wrote stays, with no mark that the code changed.
- **For the lead, in the first CI run.** The speed test of the page now
  compares with a fixed reference page on the same machine (D712, 12g). Read
  the line `first picture on the normal machine` in the log of the job
  `browser`: it should be near 250 ms.

The release `0.1.0-alpha.26` (release B of the content folders and the static
folders, `28a`, D713 to D719: Go, Rust and the assets folder of a Wrangler
file; the routes of CakePHP with `:controller` and `:action`, `31e`, D730 to
D736) was followed on 2026-12-24 (run 51578594693), with the tag on 88b19791.
The fifteen crates are on crates.io, and the public install was tested. The
branch starts from the merge of `feat/folders-go-rust` into `development` (aa2b1c74). It adds no crate: the
list of `.github/release/publish-new-crates.sh` is empty (its dry run says
"nothing to publish"), and the job `crates` publishes the fifteen crates with
Trusted Publishing. `cargo xtask view --check 0.1.0-alpha.26` passes; the
views of `0.1.0-alpha.2` to `0.1.0-alpha.25` do not change. The map data
keeps format 8 and the snapshot version 10:

- **An older share.** The live map that `0.1.0-alpha.26` made for its site
  differs from the one of `0.1.0-alpha.25` only in `made`, so the test of the
  older shares gives a share of `0.1.0-alpha.25` the file
  `snapshot-10.json`. A real share that a release build of `0.1.0-alpha.25`
  (c86dfbd9) sent to a local service with this branch also opened with its
  view.
- **A repository on `0.1.0-alpha.25`.** A release build of `0.1.0-alpha.25`
  (c86dfbd9) made the map of each example of `testdata/examples/` that it can
  read (176), then a release build of this branch ran on each.
  - In 168 examples only the version and the list "What the map did not look
    for" change: the general entry of Go and Rust folders is gone, and a
    repository with Go or Rust gets the entries with the names of the
    libraries.
  - The 8 other examples have folders of Go, Rust or a Wrangler file, or
    CakePHP routes. New pages come in 4 of them. No page goes.
  - In 4 of these examples, `open` on the old map gives exit 0, `check` on it
    gives exit 1, and `check` of `0.1.0-alpha.25` on the new map gives exit 2.
  - A text that `0.1.0-alpha.25` wrote stays, with no mark that the code
    changed, also when the files of an App move into a new folder part
    (D760, from `fix/old-text-after-update`). The binary of `0.1.0-alpha.25`,
    then the one of this branch, ran on `content-rust`, `content-go`,
    `content-worker`, `mixed-worker-website-cases`, `php-cakephp-colon-keys`
    and `mixed-react-fastapi`, with a text for each part, by `map` and by the
    hook: only values of `code` change in the description files, `check`
    passes after the update, also in a clone with one commit. In a commit
    that adds a file to the App of the root folder, this App has the mark,
    because its files changed.
  - A folder of code that becomes a static folder needs no description: `map`
    names its old text and `ikarita describe --prune`.

The release `0.1.0-alpha.27` (the releases A and B of the new map, `33a` and
`33b`, D740 to D759 and D770 to D784; the faster Python reader, `32e`) was
followed on 2026-12-25 (run 51612677493), with the tag on 2f03ecf3. The fifteen
crates are on crates.io, and the public install was tested. The branch starts from the merge of
`feat/request-map` into `development` (2e5fc45f). It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says "nothing to
publish"), and the job `crates` publishes the fifteen crates with Trusted
Publishing. `cargo xtask view --check 0.1.0-alpha.27` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.26` do not change. The map data has format 9
and the snapshot version 12 (D770):

- **Two repairs on the release branch.** The general entry of D782 was in the
  spec and in no code, so no map said that it did not look for the path of a
  request in another framework. And the page of the settings of CakePHP named
  `config/routes.php` as a folder.
- **An older share.** A share of `0.1.0-alpha.26` holds a snapshot 10, so the
  test of the older shares gives it the file `snapshot-10.json`, and the view of
  this version refuses it. A real share that a release build of
  `0.1.0-alpha.26` (88b19791) sent to a local service with this branch opened
  with its own view.
- **A repository on `0.1.0-alpha.26`.** A release build of `0.1.0-alpha.26`
  (88b19791) made the map of each example of `testdata/examples/` that it can
  read (176), then a release build of this branch ran on each.
  - In each one, `open` on the old map gives exit 0, `check` on it gives exit 1,
    and `check` of `0.1.0-alpha.26` on the new map gives exit 2. No page goes.
  - In 165 examples only the version and the general entry of D782 change.
  - The 11 others have PHP. New pages come in 9 of them (CakePHP and Laravel):
    the routes, the settings and the folders of templates.
  - A text that `0.1.0-alpha.26` wrote stays, with no mark that the code
    changed (D760): tested by `map` and by the hook, with a text for each part
    of ten examples (eight with PHP, one with Rust, one with Python). In a
    commit that adds a file to the App of the root folder, this App has the
    mark, because its files changed.
- **The names of files in no commit (D757, D780).** A release build of
  `0.1.0-alpha.26` names new files in a page of `open --out`, for content
  folders and static folders: the path of the folder part, the list of the
  changed files and `codeLinks.notCommitted`. It counts them too. Files that
  git ignores are not named. The build of this branch names none.
- **The text of the GitHub Release.** The workflow writes only "ikarita
  <version>." After the publication the lead added the section "New since" of
  the README to it, with "Fixed: a shared map could name files that you never
  committed" and the notes for the update.

The release `0.1.0-alpha.28` (the text of a file in the map, `34a`, D810 to
D815, and release C of the new map, `33a` and `33b`, D785 to D794) was
followed on 2026-12-25 (run 51693389937), with the tag on b71abb11. The fifteen
crates are on crates.io, and the public install was tested. The lead added the
section "New since" of the README to the page of the GitHub Release. The branch
`release/0.1.0-alpha.28` starts from dbf317b6 of
`development`. It adds no crate: the list of
`.github/release/publish-new-crates.sh` is empty (its dry run says "nothing to
publish"). `cargo xtask view --check 0.1.0-alpha.28` passes; the views of
`0.1.0-alpha.2` to `0.1.0-alpha.27` do not change. The map data keeps format 9
and the snapshot has version 13 (D786):

- **Texts.** `ikarita share --help` said that the snapshot is what `open` shows.
  It now says what is not in it (D757, D780) and that it never holds the text of
  a file. The skill has the section "Addresses to check" in step 3 of "Before
  you change code". The guide "Read the map" has "Read a file in the map" and
  "Addresses to check", with two pictures that
  `tests/browser/pictures/guide.js` makes.
- **An older share.** A share of `0.1.0-alpha.27` holds a snapshot 12, so the
  test of the older shares gives it the file `snapshot-12.json`. A real share
  that a release build of `0.1.0-alpha.27` (2f03ecf3) sent to a local service
  with this branch opened with its own view. A share of this version shows the
  addresses, sends no request for the text of a file, and says how to read one.
- **A repository on `0.1.0-alpha.27`.** A release build of `0.1.0-alpha.27`
  (2f03ecf3) made the map of each example of `testdata/examples/` that it can
  read (177), then a release build of this branch ran on each.
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.27` on the
    new map gives exit 2. No page comes and no page goes.
  - In 170 examples only the version changes. The 7 others are CakePHP and
    Laravel: the section `Addresses to check`, and in 2 of them new lines from
    the code to a setting or to a layout (D787).
  - A text that `0.1.0-alpha.27` wrote stays, with no mark that the code
    changed: tested by `map` and by the hook, with a text for each part of ten
    examples (seven with PHP, one each with Rust and Python, and
    `example-shop`). A real change of the code gives the mark.
- **A fault that the new speed test found (D800).** The walk from each route
  went two times through each stop of the map, so a large PHP app needed more
  time with each route: the growth of PHP was 6.26 (at most 4) in the debug
  build. A route now costs only its own way. In the page, a box counts the
  addresses of the app no more: the view Change of a folder with 250 controllers
  and 2 000 routes needs 100 ms in place of 175 ms. The map, the page data and
  the committed pages of ten public PHP apps and of each example are the same
  before and after.
- **The packages.** `cargo package` makes the fifteen crates and builds each one.
  `cargo install` of the unpacked packages, in an empty folder and with the
  versions of the lock file, gives a command that makes, checks and opens a map.
  The install from crates.io can be tested only after the publication.

The release `0.1.0-alpha.29` is published on 2026-12-25 (run 51747034206, the tag
on 9c49a5e5). The first CI run stopped in the tests of the share service, which
`cargo xtask ci` does not run: run `cargo test --test share` before each release.
It has the way of one address for CakePHP and
Laravel (`35a`, D850 to D857), the clear picture of the impact (`12b`, `12c`,
D840 to D843), the map of a Go app with a missing or an old `go` (`05a`, D858 and
D859), and the facts of the Rust reader (`33d`), because the PHP facts have the
same form. The picture of a Rust app (`33c`) is not in it. It adds no crate. The map data
keeps format 9 and the snapshot has version 14 (D850):

- **Texts.** The guide "Read the map" has "Follow one address" with a picture that
  `tests/browser/pictures/guide.js` makes. The tool of the pictures stopped at the
  picture of the impact, because its note is shorter now; it makes all pictures
  again.
- **An older share.** A share of `0.1.0-alpha.28` holds a snapshot 13, so the
  test of the older shares gives it the file `snapshot-13.json`, the live map
  that `0.1.0-alpha.28` made for its site.
- **A repository on `0.1.0-alpha.28`.** The published binary of `0.1.0-alpha.28`
  (macOS arm64, its checksum compared) made the map of each example of
  `testdata/examples/` that it can read (180), then a release build of this
  branch ran on each.
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.28` on the
    new map gives exit 2. No page comes and no page goes. The example with a
    page that is not of ikarita (`committed-map-safety`) fails in both versions,
    as it must.
  - In 52 examples only the version changes. In 119 the line `calls through a
    trait` goes too. The 9 others are Axum apps (the complete addresses,
    the handlers and the entries of what the map did not look for) and the two
    new examples with CakePHP and Laravel (the queries with no known table, and
    one address more in "Addresses to check").
  - `go-newer-version`, which `0.1.0-alpha.28` refuses, has a map now.
  - A text that `0.1.0-alpha.28` wrote stays, with no mark that the code
    changed: 185 texts in seven examples (three with PHP, one each with
    Rust, Python and Ruby, and `example-shop`), by `map` and by the hook.
- **A repaired fault.** In `0.1.0-alpha.27` and `0.1.0-alpha.28` a mouse click on
  `+N more` in the picture of a request opened nothing, because the move of the
  picture took the pointer first. A browser test clicks it now.
- **The joined tables.** The review of the lead found that the way did not name a
  table that a query joins. The PHP reader reads the joins, the associations and
  the relations now, with the table between two ([35a](/spec/35a-follow-one-address.md),
  "How sure it is"). In four public apps 79 of 627 tables named by the text of a
  join were missing, and now none.
- **The usual shares of the speed tests.** PHP is now 0.310 and Python 0.195
  ([16b](/spec/16b-tests-release.md)).

The release `0.1.0-alpha.63` is published on 2026-12-31 at 16:57 (run 52924239777, the tag on 3266a2405). The CI of `development`
(run 52902398300) was green after one new try, and the one of `main` (run 52912453008) at the first try. An open folder of a CakePHP app
tells its part of the way (D1175, [33i](/spec/33i-inside-a-folder.md)), and in `Model/` the tables come first and an entity asks nothing
(D1176). The lead decided both, and the owner has not confirmed them. The live checks were good. The
release adds no crate. The map data keeps format 10 and the snapshot version 21.

The release `0.1.0-alpha.64` is published on 2026-12-31 at 20:12 (run 52950438508, the tag on 153f70854). The CI of `development`
(run 52937074502) was green after one new try, and the one of `main` is run 52945140349. The run before (52931237557) was red in the
privacy test of the page as a file, and the test is repaired. An open folder of a Rust app tells its part of the way
([33i](/spec/33i-inside-a-folder.md), D1177 to D1179). The lead decided them, and the owner has not confirmed them. The live checks were
good. The release adds no crate.

The release `0.1.0-alpha.65` is published on 2026-12-31 at 23:11 (run 52971772061, the tag on 7fa3ed1b7), at the third try: GitHub gave no Mac
two times, and no test was red. The CI of `development` (run 52961797781) and the one of `main` (run 52966487704) were green at the first try. An open
package of a Go app shows its files (D1180 to D1185, [33i](/spec/33i-inside-a-folder.md)), and an app whose values follow each other in a
circle gets its map (D1187, [16b](/spec/16b-tests-release.md)). The lead decided them, and the owner has not confirmed them. The release
adds no crate.

The release `0.1.0-alpha.66` is published on 2027-01-01 at 00:19 (run 52985779079, the tag on 6f813fa1c).
The CI of `development` (run 52973529268) was green after one new try, and the one of `main` (run 52980595311) at the first try.
An open folder of a Laravel app tells its part of the way (D1188, D1190, [33i](/spec/33i-inside-a-folder.md)), the components of Livewire answer
beside the controllers (D1189, [33b](/spec/33b-request-map-work.md)), and on a phone an open folder starts at its own files (D1186,
[12h](/spec/12h-page-narrow.md)). The lead decided them, and the owner has not confirmed them. After the publication, the lead checked the installer, the pages of the site, the five example maps on the computer and on the phone, and the released program on private apps.
The checks were good. The release adds no crate.

The release `0.1.0-alpha.67` is published on 2027-01-01 at 01:43 (run 52998511224, the tag on 81c891b59).
The CI of `development` (run 52988450225) and the one of `main` (run 52993333223) were green at the first try.
An open folder of a FastAPI or a Django app tells its part of the way (D1191, [33i](/spec/33i-inside-a-folder.md)), and the schedules stand at the
left of an open folder in each stack after Rails (D1192). The lead decided them, and the owner has not confirmed them. After the publication, the lead checked the installer, the pages of the site, the five example maps on the computer and on the phone, and the released program on private apps.
The checks were good. The release adds no crate. It is the last release of the series `0.1.0-alpha.63` to `0.1.0-alpha.67`.

The release `0.1.0-alpha.62` is published on 2026-12-31 at 02:34 (run 52798774096, the tag on a43bcf7fb). The CI of `development`
(run 52765667258) was green after five new tries, because GitHub had no Mac, and the one of `main` (run 52787736525) after one new try.
In the view Impact, a click on a box opens its card again (D1172); the fault was there since `0.1.0-alpha.30`. The helpers of a Rust, a Go
or a Python app stand in two columns when the picture gets at least one tenth larger (D1173, [33c](/spec/33c-request-map-rust.md)), and
such a picture starts at its left side on a phone (D1174, [12h](/spec/12h-page-narrow.md)). The owner asked for the two columns and
accepted them; he has not confirmed D1172 and D1174. The release adds no crate. The map data keeps format 10 and the snapshot
version 21. The style and the script of a local page have 223 977 of 224 000 bytes, and the two files for a phone 11 997 of 12 000.

The release `0.1.0-alpha.61` is published on 2026-12-30 at 19:34 (run 52727026095, the tag on 6a1a91034). The CI of `development` (run 52712783694) and the one of `main` (run 52719010058) were green with no new try. An address that the map can
follow is the link of its row, and its file is a quiet link (D1171, [12e](/spec/12e-page-card.md)). On a phone, the text of a card that
moves goes below the ground of the head and not below its two buttons ([12h](/spec/12h-page-narrow.md)). The owner asked for the link
and accepted it. The release adds no crate. The map data keeps format 10 and the snapshot version 21. The style and the script of a
local page have 223 747 of 224 000 bytes, and the two files for a phone 11 996 of 12 000.

The release `0.1.0-alpha.60` is published on 2026-12-30 at 17:52 (run 52710191142, the tag on 6e4eb0eb4). The CI of `development` (run 52683657227) and the one of `main` (run 52700846965) were green. The map follows a request
in a Django app ([33m](/spec/33m-request-map-python-django.md), D1154 to D1168). The middleware, the sign-in, the templates, the tables of
packages and the admin stay gaps, and the texts say it. The lead accepted the rules, and the owner has not confirmed them. The release
adds no crate. The map data keeps format 10 and the snapshot version 21, with one more key that can be absent (`tableHomes`). The style
and the script of a local page have 223 592 of 224 000 bytes. It has all of `0.1.0-alpha.59`, which was not published.

**The release `0.1.0-alpha.59` is not published, and it never will be** (D1170): no tag, no crate, no GitHub Release. All of it is in
`0.1.0-alpha.60`. The CI of `development` (run 52648122262) was green with 297 ms. The CI of `main` (run 52658638701, eef5ae28a) was
red in `browser (chromium)`, `speed.spec.js:49`. The page was under the limit of 300 ms, with 265 ms. The control failed: the page with
40 % more work showed 286 ms and must be over 300. So the measurement could not find a slower page. The last six runs of CI gave 237 to
298 ms for almost the same page. The repair is in the test (D1169), not in the page. The view of `0.1.0-alpha.59` was in
`share-service/assets/v/` and is removed: with no tag, no share of it exists (D84).

What it had: the map reads the
tables of SQLAlchemy and SQLModel ([33l](/spec/33l-request-map-python-orm.md), D1147 to D1150), and an app whose tables it cannot
reach says so (D1151). The card of a table has the docstring of its class (D1152), and two files with one name get their folders
(D1153). The lead decided the details, and the owner has not confirmed them. The release adds no crate. The map data keeps
format 10 and the snapshot version 21. The style and the script of a local page have 223 286 of 224 000 bytes.

The release `0.1.0-alpha.58` is published on 2026-12-30 at 09:38 (run 52644108381, the tag on 921085363). The CI of `development`
(run 52630256305) and the one of `main` (run 52637829073) were green at the first try. The map follows a
request in a FastAPI app whose tables are in the text of SQL ([33k](/spec/33k-request-map-python.md), D1139). A query with an
unknown text has a word (D1144), the box of a database says `36 of 37 tables` (D1145), and a box that an address passes is
not pale (D1146). The owner asked for the path of a request in Python; the lead decided the details, and the owner has not
confirmed them. The tables of SQLAlchemy, SQLModel and Django models are the next steps. The release adds no crate. The map
data keeps format 10 and the snapshot version 21. The style and the script of a local page have 222 989 of 224 000 bytes.

The release `0.1.0-alpha.57` is published on 2026-12-30 at 07:25 (run 52617961072, the tag on 93f05ba48). The CI of
`development` (run 52582349766) was green at the eighth try: in the seven before, `test (macos-15)` got no machine, and
no test was red. The CI of `main` (run 52611800020) was green at the first try, 14 of 14 jobs. After it, the site, the
Docs, the menu on a phone and the example maps were opened live, with no error in the page. A route or a
table that is missing has a word on the first page of the map ([39d](/spec/39d-nothing-silent.md), D1135, D1136), the
Docs have a page for it (D1137), and the site has a menu in a narrow window (D1138). The map of the link of a comment
says what it counts and names the branch (D1133, D1134). The page reads the code of the cards after the first picture
(D1142). The owner asked for the menu; the lead decided the others, and the owner has not confirmed them. The release adds
no crate. The map data keeps format 10 and the snapshot version 21. The style and the script of a local page have
222 498 of 224 000 bytes. It has all of `0.1.0-alpha.56`, which was not published.

**The release `0.1.0-alpha.56` is not published, and it never will be** (D1143): no tag, no crate, no GitHub Release. All of
it is in `0.1.0-alpha.57`. The commit is bcb9d29c9, on `release/0.1.0-alpha.56`. The test of the first picture
(`speed.spec.js:49`, limit 300 ms on the normal machine) was red in two of three rounds:

| Run | Attempt | First picture | Result |
| --- | --- | --- | --- |
| `development`, 52543106252 | 1 | 304 ms | red |
| `development`, 52543106252 | 2 | under 300 ms | green; `test (macos-15)` got no machine |
| `development`, 52543106252 | 7 | - | all 14 jobs green |
| `main`, 52567803288 | 1 | 328 ms (page 176.9 ms, reference page 136.3 ms) | red |

Its view was in `share-service/assets/v/` and is removed: with no tag, no share of it exists (D84). `0.1.0-alpha.57`
still had the folder, and the job `view` was red for it (run 52574785296, the browsers were green).
No check on a computer saw it before, because `cargo xtask ci` did not run this check. Now it does.

The page had come near to the limit in many small steps, the largest one in `0.1.0-alpha.49`. The repair is D1142.

What it had: the first page
of a map has the limits of its own apps (D1130), a test proves the table of the frameworks (D1131), and a double click
is two clicks on one row (D1132): [39b](/spec/39b-your-stack.md). The lead decided the three; the owner has not
confirmed them. The release adds no crate. The map data keeps format 10 and the snapshot version 21. The page that `open`
writes to a file with the button `Share` has 223 990 of 224 000 bytes of style and script.

The release `0.1.0-alpha.55` is published on 2026-12-29 at 23:36 (run 52537857890, the tag on 4af0423c2). The run passed
at the first try. The CI of `development` (run 52517054580) was green at the third try: in the two before,
`test (macos-15)` got no machine, and nothing else was red. The CI of `main` (run 52530310484) was green at the first
try. The fifteen crates are on crates.io, and the GitHub Release has its six files. The site has the
Docs, 27 pages in six groups, in place of the nine pages of the reference ([39a](/spec/39a-two-doors.md), D1127 to D1129),
and each old address leads to its new place. All pictures of the map on the site were made again with
`tests/browser/pictures/make.js`, except the five of the page Examples, which show the page of today. The release adds no
crate. The map data keeps format 10 and the snapshot version 21, and the page code does not change.

The release `0.1.0-alpha.54` is published on 2026-12-29 at 20:40 (run 52508709919, the tag on b1593583e). The run passed
at the first try. The CI of `development` (run 52478007597) passed at the fourth try: in the three before,
`test (macos-15)` got no machine, and nothing else was red. **The CI of `main` (run 52493693836) had a red test.** At the first
try, `browser (webkit)` failed in `read-hostile.spec.js:74`, one of 722 tests: the text of a file did not come. At the
second try of the same commit this job was green. The run was green at the fourth try, because `test (macos-15)` got no
machine in the first three. **The cause of the red test is not known.** The code is old: the same test failed on
2026-12-28 in run 52294976821. The next version, `0.1.0-alpha.55`, has a measurement that looks for the cause in CI
(`tests/browser/specs/read-repeat.spec.js`).

The measurement of `0.1.0-alpha.55` in CI (run 52517054580) was green: 24 of 24 texts came, the slowest after 156 ms, and the
limit of the test is 5 s. So a slow machine alone does not explain the fault. With a fault in 1 of 20 tries, 24 good
tries still happen in about 3 of 10 cases, so this is no proof that it is gone. In the two red runs, the steps before were
slow too (4.1 and 4.9 s). So the measurement stays in `0.1.0-alpha.56`, and 6 of its 12 new pages now have a second page
beside them that draws the large document again and again. It ends in less than 60 s.

The measurement of `0.1.0-alpha.56` in CI (run 52543106252) was green too, but one of its three parts had no try. A new page:
6 of 6 texts came, the slowest after 143 ms. A new page beside a busy one: 5 of 5, the slowest after 223 ms. The same
page: **0 tries**, because the first two parts used the 60 s. The test that was red before needed 4.3 s in this run. So the
two versions have 35 tries together, with no failure, and **the cause is still open**. From `0.1.0-alpha.57`, each part
has its own share of the time. The same page is the first part, with the three files in the order of the test that was
red. A part with no try says `NOT MEASURED`.

The measurement of `0.1.0-alpha.57` in CI (run 52582349766) was green, and each part had its tries. The same page: 12 of
12 texts came, the slowest after 183 ms. A new page: 6 of 6, the slowest after 111 ms. A new page beside a busy one: 6 of
6, the slowest after 155 ms. So the three versions have 59 tries together, with no failure, and **the cause is still open**.

The comment of a pull request can have a link to the map, off at the start ([37a](/spec/37a-pull-request-comment.md),
[37b](/spec/37b-comment-command.md), D1121 to D1124), and in the view Change everything that did not change is pale
([38a](/spec/38a-only-the-change.md), D1125, D1126). No link was made on GitHub yet: the job installs ikarita from
crates.io, so the first try comes now. The release adds no crate. The map data keeps format 10 and the
snapshot version 21. The page code has 223 929 of 224 000 bytes, and the two files of the phone 11 995 of 12 000. The
maps of the page Examples use the view of this version. Six pictures of the site still show the view Change with
strong boxes: `app-changes`, `app-changes-full`, `change`, `why`, `next-change` and `rails-change`.

The release `0.1.0-alpha.53` is published on 2026-12-29 at 16:17 (run 52467153911, the tag on 62527221d). The CI of
`development` (run 52456585115) passed. The CI of `main` (run 52460496124) passed at the second try: at the first,
`test (macos-15)` got no machine. Before, three rounds of `development` were red on the lost tap (runs 52435227463,
52445360217 and 52451953489), and the third one measured the cause ([12h](/spec/12h-page-narrow.md)). The live site was
checked at 390 px in Chromium and WebKit: the five example maps open, and a tap opens the panel of a box. In Chromium a
tap directly after a fast swipe opens it too. The owner accepted the phone layout from the pictures; a test on a real
phone is still open. The page has a layout for a window under 1024 px (D1116 to D1120), and the button in the card of a
folder leads to the folder ([12e](/spec/12e-page-card.md), D1115). The release adds no crate. The map data keeps format
10 and the snapshot version 21. The page code has 223 955 of 224 000 bytes, and the two files of the phone 11 995 of
12 000. The maps of the page Examples use the view of this version.

The release `0.1.0-alpha.52` is published on 2026-12-29 at 09:56 (run 52415156729, the tag on 223fc86c9). The run
passed at the second try: at the first, GitHub had no Mac for one build. The CI of `development` (run 52405759804)
and the CI of `main` (run 52410521257) passed.
Each name of a file or a folder in a card opens ([12e](/spec/12e-page-card.md), [34a](/spec/34a-read-files.md),
D1113), and a mark in a full row keeps its width (D1114). The release adds no crate. The map data keeps format 10
and the snapshot version 21. The page code has 223 946 of 224 000 bytes. The first picture takes 279 ms, and
277 ms in `0.1.0-alpha.51` in the same run. The maps of the page Examples use the view of this version.

The release `0.1.0-alpha.51` is published on 2026-12-29 at 05:10 (run 52370906445, the tag on d97e01662). The CI of
`development` (run 52337454294) passed at the sixth try: GitHub had no Mac. The CI of `main` (run 52361196875)
passed at the second try: at the first, the install of the browser hung for 30 minutes in `browser (webkit)`.
A click on a place of a card opens the file in the map, at its marked line, and a click on a file of a shared map
opens it on GitHub ([34a](/spec/34a-read-files.md), [12e](/spec/12e-page-card.md), D1111). The release adds no
crate. The map data keeps format 10 and the snapshot version 21. The page code has 223 985 of 224 000 bytes. The
first picture takes 279 ms, and 277 ms in `0.1.0-alpha.50` in the same run. The maps of the page Examples use the
view of this version.

The release `0.1.0-alpha.50` is published on 2026-12-29 at 01:23 (run 52330034506, the tag on 0ec0160ed), with
15 crates and 6 files. The CI of `development` (run 52300842437) passed at the second try: the Intel Mac reached
the limit of 45 minutes at the first. The CI of `main` (run 52315052051) passed at the third try: GitHub had no
Mac for `test (macos-15)` two times. The release also shows the description of a part in the card again (D1112).
It reads Next.js and React files that the parser refused ([19a](/spec/19a-js-reader.md),
[22c](/spec/22c-website-api-pages.md), D1109, D1110). The release adds no crate. The map data keeps format 10 and
the snapshot version 21. In 14 public projects there are 12 new URLs, and no URL, part or relation of the map is
gone. The files read only in part went from 162 to 31. `map` of a made repository of 1 000 files takes the same
time as before (0.37 s).

The release `0.1.0-alpha.49` is published on 2026-12-28 at 19:43 (run 52270808246, the tag
on 38323031e). It also repairs the two faults that the text of `0.1.0-alpha.48` names (D1108).
In a large repository a commit and `open` are faster ([03e](/spec/03e-command-runner.md),
[09a](/spec/09a-committed-map.md), [13a](/spec/13a-compared-point.md), D1090 to D1092, D1100, D1101, D1104 to
D1107), and the tool believes only the kept files that the same user wrote (D1103). The release adds no crate.
The map data keeps format 10 and the snapshot version 21.

- **The same map.** `map --dry-run --json` of 205 repositories (the examples, made repositories, Django and
  Excalidraw) gives the same bytes as `0.1.0-alpha.48`, in a run that keeps the results and in one that uses them.
- **The time after the merge**, the medians of three rounds against `0.1.0-alpha.48`, in seconds. Excalidraw: a
  commit 0.99 and 0.28, `map` with no change 0.95 and 0.27, `open` the first time 1.96 and 0.85, again 1.02 and
  0.37, after a commit 1.96 and 0.38. A made repository of 1 000 files: 1.15 and 0.26, 1.13 and 0.25, 2.11 and
  0.75, 1.13 and 0.34, 2.14 and 0.35. The numbers of 10 000 files are of the branch before the merge, against
  `0.1.0-alpha.47`.
- **The cost.** The first run of 10 000 files takes 13.0 s of processor time (`0.1.0-alpha.48`: 10.6 s), and its
  largest process has 861 MB (811 MB).
- **The page.** The style and the script of the local page have 223 953 bytes (224 000).

The release `0.1.0-alpha.48` is published on 2026-12-28 at 16:41 (run 52245646334, the tag
on 97703a189). Its release text names two faults that `0.1.0-alpha.49` repairs: the number of pages in a box, and
a rule such as `lib/` that stops the map.
A repository with several programs has a first picture that a person can read
([33j](/spec/33j-repository-picture.md), D1089, D1098), and an open folder of a Next.js or Rails app tells the
flow ([33i](/spec/33i-inside-a-folder.md), D1086 to D1088, D1097). The owner said yes to both and to the page
Examples. The release adds no crate. The map data keeps format 10 and the snapshot has version 21 (D1096).

- **The other stacks wait.** Laravel, Rust, Go, Python, CakePHP, other Ruby programs and plain TypeScript
  show an open folder as before. The release text and the guide say it.
- **The last row of an open folder.** The check of the guide found that a click on `+8 more` did nothing, and
  that a file with no row had no card. Both are repaired.
- **The size.** The page of ten public projects, against `0.1.0-alpha.47`: eight are 9 to 31 % smaller, one is
  the same, and one small app is 3 % larger.
- **The page Examples.** The five maps are made again from the same commits. Campfire is the first. Each project
  has a link to its code at the commit of the map, its stack and its licence. The home page and the foot of
  the site link to the page. It says that the projects have no relation to ikarita.
- **The home page** links to the code of the bike workshop in Next.js. This repository is public since
  2026-12-28.
- **A large folder.** The complete list of a folder of 81 files showed at 16 %, and nobody could read it. Now
  its rows are in columns: 52 % at 1440 × 900, and 39 % for 300 files (`0.1.0-alpha.47`: 35 % and 25 %).
- **The speed of the first picture.** The check of GitHub stopped the release: the first picture of
  `example-fleet` took 304 ms, and the limit is 300 ms (12g). The versions `.44` to `.46` took 255 to 262 ms
  there. The cause is the new picture of a repository: 25 boxes and 14 lines in place of 7 and 5. The short
  form of the data and the columns are not the cause. The page now does less before this picture (D1099).
  On one Mac, 5 series of 9 loads in turns: `0.1.0-alpha.47` 264 ms, before the repair 291 ms, after it
  278 ms. So the space under the limit is smaller than before: the next change of the first picture must
  measure it before the merge.
- **The page.** The style and the script of the local page have 223 855 bytes (224 000).
- **The tests.** `cargo xtask ci` and the complete browser tests in Chromium, Firefox and WebKit run as the last
  step, on the last commit itself.

The release `0.1.0-alpha.47` is published on 2026-12-28 at 07:00 (run 52158995826, the tag
on 92f68e321).
You can look behind the card, follow a URL from the card of its page, and close the legend (D1075 in
[12c](/spec/12c-page-views.md), D1076 in [12e](/spec/12e-page-card.md), D1077 in
[35a](/spec/35a-follow-one-address.md)). The owner asked for the three. The release adds no crate. The map
data keeps format 10 and the snapshot keeps version 20.

- **The folded line.** The first version cut a short kind although there was room: `app FOLD…`. Now a word is cut
  only when the line is full, and a long name has more room than a long kind. A test measures it in the
  three browsers, at 1440 px and at 390 px.
- **The picture stays.** The public example pages were compared before and after the change, before the last
  repairs of the texts of the card: 0 of 427 positions and 0 words of the picture are different.
- **The guide.** It says how to fold the card, how to close the legend and where `Follow` is. All its pictures were
  made again. They showed one more fault: in a list of addresses, a method on its own line started one
  character too far to the right. It is repaired.
- **The page.** The space came from repeated code. The style and the script of the local page have
  223 901 bytes (224 000): the next change of the page must make space first.
- **A security repair**, on 2026-12-28 (D1093 to D1095). Nothing is written or deleted outside of a repository
  through a link: below the git folder ([13a](/spec/13a-compared-point.md)), in the working folder
  ([09a](/spec/09a-committed-map.md)) and with `ikarita hooks` ([11b](/spec/11b-freshness-setup.md)). The fault is
  also in `0.1.0-alpha.46`. A false text in a kept file is known and not repaired yet.
- **Not done.** The update of the examples from `0.1.0-alpha.46` did not run: no reader changed.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 611 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci`
  runs as the last step, on the last commit itself.

The release `0.1.0-alpha.46` is published on 2026-12-28 (run 52137885128, the tag
on 07074789c). `ikarita comment` says what a change does and which URLs to check,
and `ikarita comment --on` keeps this text in each pull request on GitHub (D1040 to D1057, in `37a`
and `37b`). The map has the routes of `.route_with_tsr` (D1052). The release adds no crate. The map
data keeps format 10 and the snapshot keeps version 20.

- **Not done: a comment on the real GitHub.** The tests run the scripts of the two jobs with a
  stand-in for GitHub on the same computer. The first real comment waits for the owner.
- **Five real changes of public apps**, compared with the text of the feature branch before
  `0.1.0-alpha.42` to `0.1.0-alpha.45` came in. Four texts are the same: lobsters `5da42d7`, miniflux
  `24a9a31`, docs.rs `120306b` and crates.io `3965bae`. In lobsters `4db13e6`, 154 of 178 URLs use the
  change, before 151. The new ones are `/login/2fa`, `/login/forgot_password` and
  `/login/reset_password`. They are right: the layout of their page uses `extras/routes.rb`, and before
  `0.1.0-alpha.42` the error classes at the top of the controller hid the layout.
- **The number of the App.** In laravel.io at 7c834a7 the comment says 59 URLs, and the box of
  `routes/` says 58, because `/up` is in `bootstrap/`. A test has the same case.
- **A repository on `0.1.0-alpha.45`.** Local builds of the two versions, with the mark of a release,
  ran on each of the 195 examples. `0.1.0-alpha.45` can make the map of 194. `check` on the old map
  gives exit 1, and `check` of `0.1.0-alpha.45` on the new map gives exit 2. After `map`, `check` gives
  exit 0 for 193; `committed-map-safety` fails, as it must. In all 194 only the version changes, and no
  new file is there. The same is true for crates.io, lobsters, miniflux and laravel.io. In docs.rs, 44
  of 268 pages change: the map has 80 URLs, before 44.
- **A repository with the comment.** `map` changes the version in the two CI job files and names both
  in its `git add` line. The hook of a commit puts both in that commit.
- **An older share.** A share of `0.1.0-alpha.45` uses `snapshot-20.json` in its test too.
- **After the merge of `0.1.0-alpha.45`** with its repairs, on `merge/45-into-46`: the view, the site and
  the pictures are made again. The five changes, the number of laravel.io, the 195 examples, the five
  public apps and the repository with the comment ran again, and each number above is the same.
- **The page.** The style and the script of the local page have 223 703 bytes (224 000), and `/why.js` with
  its style 21 478 (21 500, D1023).
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 551 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci` runs as the
  last step, on the last commit itself.

The release `0.1.0-alpha.45` is published on 2026-12-27 (run 52094575542, the tag
on 0e55ffebb). The first picture starts at the main file of the routes, and each
box says only the URLs of its own files (D1070 to D1074, in `33a`, `33b` and `33c`). The release adds
no crate. The map data keeps format 10 and the snapshot keeps version 20, with one new optional key,
`request.others`.

- **Public apps**, with the programs of `0.1.0-alpha.44` and of this version. cakephp-sandbox: 377
  URLs on the class of a plugin before, now 32 on `config/routes.php` and 344 on `plugins/`; the
  other one was a page of a JavaScript library, not an address. foodcoopshop: 146, now 76 and 70.
  passbolt_api: 217, now 47 and 170. crates.io and memos: the same 5 and 10 URLs, now with `more are
  not read`.
- **The guide.** Its pictures were made again. On the map of laravel.io the box of `routes/` says 58
  URLs, before 59: `/up` is in `bootstrap/`. The app still has 59 addresses. The numbers 1 of 59, 7 of
  59, 3 parts, 22 more and 27 `approximate` are the same.
- **A repository on `0.1.0-alpha.44`.** Local builds of the two versions, with the mark of a release,
  ran on each of the 195 examples. `0.1.0-alpha.44` can make the map of 194. `check` on the old map
  gives exit 1, and `check` of `0.1.0-alpha.44` on the new map gives exit 2. After `map`, `check` gives
  exit 0 for 193; `committed-map-safety` fails, as it must. In all 194 the version and one line of the
  limits change. In 4 of them 2 pages change more. In public apps, 4 of 373 pages of cakephp-sandbox
  change, and 2 pages of foodcoopshop, passbolt_api and laravel.io.
- **An older share.** A share of `0.1.0-alpha.44` has no `request.others`. Its test uses
  `snapshot-20.json` too.
- **What stays.** A folder of plugins that is a small box at the side has its number and no arrow: so
  in foodcoopshop and passbolt_api.
- **After the merge of `0.1.0-alpha.44`** with its repairs, on `merge/44-into-45`: the view, the site and
  the pictures are made again, and all the tests ran again. The update of the 195 examples and the
  public apps did not run again: no reader changed.
- **The page.** The style and the script of the local page have 223 703 bytes (224 000), and `/why.js` with
  its style 21 479 (21 500, D1023).
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 545 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci` runs as the
  last step, on the last commit itself.

The release `0.1.0-alpha.44` is published on 2026-12-27 (run 52070254680, the tag
on e174bc8d6). A Livewire component of a Laravel app has its addresses to check,
and a route of a component has its page (D1060 to D1063, in `33b` and `31e`). The release adds no
crate. The map data keeps format 10 and the snapshot keeps version 20.

- **Two public apps**, with the programs of `0.1.0-alpha.43` and of this version. In laravel.io at
  7c834a7, 0 of 9 components had addresses, now 9 of 9. In larapaper at 83229f6, 1 of 63 routes had
  a page, now 24. Its `/dashboard` still has no page, and `DeviceDashboard.php` no address: a class
  and a Blade file both have the code, and the map does not guess.
- **The guide.** Each number of its pages about laravel.io was read again on the map of the two
  versions: 59 URLs, 7 tables, 1 of 59 for the change, 7 of 59 for `Tag.php` with 3 parts and 22
  more, and 27 `approximate`. They are the same. Only the end of the list is new: it names Livewire,
  in the pictures and in one sentence of the page about the impact. On the way of
  `GET /forum/{thread}`, the other files are 110 now, 66 before; the guide does not name this number.
- **A repository on `0.1.0-alpha.43`.** Local builds of the two versions ran on each of the 195
  examples. `0.1.0-alpha.43` can make the map of 194. `check` on the old map gives exit 1, and
  `check` of `0.1.0-alpha.43` on the new map gives exit 2. After `map`, `check` gives exit 0 for 193;
  `committed-map-safety` fails, as it must. In all 194 only the version changes. In an app with
  Livewire more changes: 73 files of the map of laravel.io, and 50 of larapaper.
- **An older share.** A share of `0.1.0-alpha.43` has the same keys as one of `0.1.0-alpha.39`, so
  its test uses `snapshot-20.json` too.
- **Not tested:** a public app with Livewire 2 or 3; only test examples have them.
- **After the merge of `0.1.0-alpha.43`** with its two last repairs, on `merge/43-into-44`: the view and
  the site are made again, and all the tests ran again.
- **The two repairs after the CI of `0.1.0-alpha.43`** came in after these tests. They change no file of
  the page. `cargo xtask ci` ran again; the complete browser tests and the tests of the share did not.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 533 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci` runs as the
  last step, on the last commit itself.

The release `0.1.0-alpha.43` is published on 2026-12-27 (run 52031838111, the tag
on 7973d86f8). The map that an agent opens has the list of the commits (I33,
D1021), and the local server gives the map only at an address with a secret (D1022), both in `23c`.
The release adds no crate. The map data keeps format 10 and the snapshot keeps version 20.

- **A coding agent.** Claude Code, with the skill and a stand-in for the browser, opened the map of a
  clone of laravel.io: the list had 11 rows, and the server continued after the end of the session.
  This was before the secret address; the tests of the commands have both.
- **A repository on `0.1.0-alpha.42`.** No reader and no code of the map changed, so an update changes
  only the version of the map. It was not run on the examples again.
- **The page.** `/differs.js` has 21 073 bytes with its style (21 500) and `/why.js` 21 055 (21 500, D1023).
  A shared page has no change but its version and two lines of code that it never uses.
- **Two repairs after the CI of `0.1.0-alpha.42`.** A call of git does not wait 20 ms after its end any
  more (`03e`). A late list of the changes loses no click and no key in the card (`36a`): the tests of
  Edit, Save, Commit and of the list ran 10 times in three browsers on a busy computer, 810 pass.
- **Two repairs after the CI of `0.1.0-alpha.43`** (run 52016664775). The job `msrv` failed: one line of
  `open` needed a Rust newer than 1.89. `cargo xtask ci` now checks this too (`16a`). In the job `test`
  on Linux x86-64, a new `open` got another port than the old server. For this failure at GitHub no
  cause is proved. **Probable:** the server of another test took the port between the old server and the
  new one. This is proved on a Mac: 7 of 40 runs with such servers, and another process had the port.
  **Not probable:** a slow old server. With 20 busy processes it closed its port before the second
  try, 20 ms later. But one slow case is real, and repaired (`23c`): with an open connection that
  asks for nothing, as browsers make, the old server closed after 1 second, about the longest wait of
  the new one.
- **An older share.** A share of `0.1.0-alpha.42` has the same keys as one of `0.1.0-alpha.39`, so
  its test uses `snapshot-20.json` too.
- **Not tested:** a real session of Codex, whose default sandbox refused a local server and the cache
  folder in a study; and the server that continues, on Linux. CI runs its tests on Linux.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 530 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci` runs as the
  last step, on the last commit itself.

The release `0.1.0-alpha.42` is published on 2026-12-27 (run 52014688796, the tag
on a1a6876b8). It has only repairs: the right checks of a Rails app (D1030,
D1031, in `33h`), and clippy for Linux in `cargo xtask ci` on a Mac (`16a`). The release adds no
crate. The map data keeps format 10 and the snapshot keeps version 20.

- **The public repositories.** Of 8 Rails apps, 7 have other addresses to check. The callbacks of
  D1030 were compared before (`33h`, "The check of the callbacks"). For D1031, 18 addresses of
  forem, discourse and fizzy change, and the reason of each was read in the code. Ten other
  addresses, chosen before the comparison, show the right view.
- **A repository on `0.1.0-alpha.41`.** Local builds of the two versions, with the mark of a
  release, ran on each of the 195 examples. `0.1.0-alpha.41` can make the map of 194. `check` on
  the old map gives exit 1, and `check` of `0.1.0-alpha.41` on the new map gives exit 2. After
  `map`, `check` gives exit 0 for 193; `committed-map-safety` fails, as it must. In all 194 only
  the version changes.
- **The page.** Its style and script are the ones of `0.1.0-alpha.41`, with another version. The
  tests of the size (224 000 bytes) and of the first picture (300 ms) pass.
- **The work of `open --out`** is more for a Rails app, in instructions of the processor: 4 % for
  discourse, 6 % for once-campfire, 10 % for mastodon and fizzy, 15 % for gumroad. The largest
  difference in processor time is 0.5 s, for gumroad (10.6 and 11.1 s). The lead accepted this
  cost: the list is right now.
- **An older share.** A share of `0.1.0-alpha.41` has the same keys as one of `0.1.0-alpha.39`, so
  its test uses `snapshot-20.json` too.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit: 1 470 pass and 13 are
  skipped. The tests of the share service (34) and of `share` (29) pass. After them came the merge
  of the final `0.1.0-alpha.41`, with the new guide and the short README: it changes no code of the
  tool. The tests of the site, the guide, the view and a shared page ran again after it.
  `cargo xtask ci` runs as the last step, on the last commit itself.

The release `0.1.0-alpha.41` is published on 2026-12-27 (run 51986524706, the tag
on 5158fbe7d). It has the right addresses of a Rust app with Axum (I30, D1018,
D1019, in `33d` and `35a`). The release adds no crate. The map data keeps format 10 and the
snapshot keeps version 20.

- **The public repositories.** Of 30 clones, 7 have another map. In windmill, 44 addresses go and
  23 come (1 060 before, 1 039 now); in openobserve, 13 go and 22 come (2 533 before, 2 542 now).
  Of each, 20 random addresses were compared with the code by hand: all 40 are right. In windmill,
  7 addresses behind `if T::CONSTANT` are still wrong, and the map names the place.
- **A repository on `0.1.0-alpha.40`.** Local builds of the two versions, with the mark of a
  release, ran on each of the 195 examples. `0.1.0-alpha.40` can make the map of 194. `check` on
  the old map gives exit 1, and `check` of `0.1.0-alpha.40` on the new map gives exit 2. After
  `map`, `check` gives exit 0 for 193; `committed-map-safety` fails, as it must. In all 194 only
  the version changes.
- **The size of the page.** The style and the script have 213 282 bytes from the local server,
  222 791 as a local page in a file, 212 721 in the mode `file` and 219 364 in the mode
  `shared`, with a limit of 224 000 for each.
- **The first picture** of `example-fleet` shows in 254 to 272 ms on the normal machine in three runs (12g),
  and the served page in 120 ms. The limit is 300 ms.
- **The work of `open --out`** is the same as in `0.1.0-alpha.40` for windmill, openobserve and
  `dubinc/dub`, in instructions of the processor (less than 5 % of difference, in both directions).
- **An older share.** A share of `0.1.0-alpha.40` has the same keys as one of `0.1.0-alpha.39`, so
  its test uses `snapshot-20.json` too.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit, with the smallest app
  of each language: 1 467 pass and 13 are skipped. The tests of the share service (34) and of
  `share` (29) pass. `cargo xtask ci` runs as the last step, on the last commit itself.

The release `0.1.0-alpha.40` is published on 2026-12-27 (run 51971298279, the tag
on e24e97a9d). Each repository with Rust has a map (I26, D986, in `04a`), one
broken manifest takes only its own parts from the map (D1010 to D1013), and the order of the
members of a workspace changes nothing (I27, D1014). The release adds no crate. The map data
keeps format 10 and the snapshot keeps version 20.

- **The public repositories with Rust.** Of 22, 9 had no map in `0.1.0-alpha.39`, and all have
  one now. The maps of the others were the same, byte for byte.
- **A repository on `0.1.0-alpha.39`.** The local builds of the two versions ran on each of the
  195 examples; the program of this version had the mark of a release, and the version in the old
  map was written as a release writes it. `0.1.0-alpha.39` can make the map of 189. `check` on the
  old map gives exit 1, and `check` of `0.1.0-alpha.39` on the new map gives exit 2. After `map`,
  `check` gives exit 0 for 188; the example with a page that is not of ikarita
  (`committed-map-safety`) fails, as it must. In all 189 only the version changes. Of the 6
  others, 5 have a broken manifest and get their first map now.
- **The size of the page.** The style and the script have 213 102 bytes from the local server,
  222 611 as a local page in a file, 212 541 in the mode `file` and 219 184 in the mode
  `shared`, with a limit of 224 000 for each. `/differs.js` and its style have 21 144 bytes, and
  their limit is 21 500 now (D1020); `/why.js` and its style have 20 968, with a limit of 21 000.
- **The first picture** of `example-fleet` shows in 247 ms on the normal machine (12g), and the
  served page in 133 ms. The limit is 300 ms.
- **The work of `open --out`** is the same as in `0.1.0-alpha.39` for `dubinc/dub` and
  `formbricks/formbricks`, in instructions of the processor (less than 1 % of difference).
- **An older share.** A share of `0.1.0-alpha.39` holds a snapshot 20, so the test of the older
  shares has the file `snapshot-20.json`, which `0.1.0-alpha.39` made.
- **The tests.** The complete browser tests in Chromium, Firefox and WebKit, with the smallest app
  of each language: 1 460 pass and 13 are skipped. One test failed, because another program took
  the port of its stopped server; the test needs no free port now, and it passes in the three
  browsers.
  The tests of the share service (34) and of `share` (29) pass. `cargo xtask ci` runs as the last
  step, on the last commit itself, after the merge of `0.1.0-alpha.39`.

The release `0.1.0-alpha.39` is published on 2026-12-26 (run 51959299232, the tag
on 8687e544f). A person can follow one address in a Next.js app (I21,
D990 to D999), in `35c`. The release adds no crate. The map data keeps format 10 and the
snapshot has version 20.

- **The way beside the card** (D1000). At 1440 × 900, no lit part of 438 addresses in 15 apps is
  under the card or out of the window. In the size of the map of the home page, a part leaves
  the window for 45 of them, in two wide apps, where 50 % is not small enough. `0.1.0-alpha.38` had the fault for Axum.
- **The size of the page.** The style and the script have 213 060 bytes from the local server,
  222 569 as a local page in a file, 212 499 in the mode `file` and 219 142 in the mode
  `shared`, with a limit of 224 000 for each (D997).
- **The first picture** of `example-fleet` shows in 256 ms on the normal machine (12g), and the
  served page in 125 ms. The limit is 300 ms.
- **The work of `open --out`** is 5 % more than in `0.1.0-alpha.38` for `dubinc/dub` and 10 %
  more for `formbricks/formbricks`, in instructions of the processor.
- **A repository on `0.1.0-alpha.38`.** The local builds of the two versions ran on each example
  that `0.1.0-alpha.38` can read (189 of 195). `check` on the old map gives exit 1, and `check` of
  `0.1.0-alpha.38` on the new map gives exit 2. After `map`, `check` gives exit 0. The example
  with a page that is not of ikarita (`committed-map-safety`) fails, as it must. No page comes and
  no page goes. In 187 examples only the version changes. In `js-next-workshop` the false line of
  `lib/payments.ts` to the database goes (D995), and in `js-pattern-next` one approximate address
  is sure.
- **The tests.** `cargo xtask ci` passes. The complete browser tests in Chromium, Firefox and
  WebKit pass: 1 424, with 13 skipped. The tests of the share service and of `share` pass.
- **A repair after these checks.** The card of work in no commit waited without an end when the
  work was in a Next.js app and in a Rust app, and no address was different. Now the wait ends.
  Only `/differs.js` of the local server changed.

The release `0.1.0-alpha.38` is published on 2026-12-26 (run 51932717692, the tag
on 4040a98b). It has three parts. The first one: the page of `ikarita open` in a
terminal shows before the ages of the descriptions are ready, and a new commit asks git only
for the ages that it can change (I18, D974), in `13b`. The second one: the folder
of the helpers of a Next.js app is open when it hides a way (I20, D977, D978), in `33g`, with
two repairs of the picture of a request (I19, D975, D976), in `33f`.
The third one: a file that ikarita cannot read removes no description (I25, D985), in `29a`.
The release adds no crate. The map data keeps format 10 and the snapshot keeps version 19.

- **The snapshot.** The new facts of the sign-in are only for the places of the picture. For
  the example `js-next-workshop` and for `boxyhq/saas-starter-kit`, the snapshots of
  `0.1.0-alpha.37` and of this version have the same keys with the same types. The view of each version
  opened the data of the other one in Chromium: each of the three pictures is the same as in
  its own view, with no error. In the cards only the number of `Indirect` is different (D987). An older view shows the open folder too.
- **The committed map.** Its 55 and 309 files are the same for these two apps, but for the
  version.
- **The time.** On a generated repository with 5 000 PHP files, each with a comment, the
  first `open` takes 2.0 s; it took 29.7 s. With 500 files it takes 0.5 to 0.9 s; it took
  2.7 to 3.3 s. The other ages are ready 24 s and 3 s after that. A click on `Share` before
  then waits for them.
- **The ages are the same.** At 320 commits of five repositories, one of them also as a
  shallow clone, the ages with the kept ones of an older commit are the ages with no cache.
- **The size.** `/age.js` and `/age.css` have 1 566 bytes, with a limit of 3 000.
- **Texts.** The README and the guide say that the date comes after the rest of the card and
  that `Share` waits for all dates.
- **The site.** The home page keeps its look. The live map of the Next.js example is at 85 % at
  1440 × 900; it was at 82 % in `0.1.0-alpha.37`. The pictures of the site and the guide are
  new.
- **The marks of an open folder.** In Impact its inside is not dim (D987), and in Change one new
  relation has one line (D988). In 86 examples with two commits, 16 of 724 marked lines do not
  show, and no relation is without its line.
- **The size of the page.** The style and the script have 215 969 bytes in the mode `local`, with
  a limit of 216 000. The next change of the page must first make room.
- **The hook.** With the rules of the third part, a commit takes the same time as with
  `0.1.0-alpha.37`: 3.4 s of processor time in the repository with 5 000 files, and 2.8 s in
  this repository, for each of the two versions.
- **A repository on `0.1.0-alpha.37`.** The local builds of the two versions, which act as
  release builds (`IKARITA_TEST_RELEASE_BUILD`), ran on each example that `0.1.0-alpha.37` can
  read (189 of 195).
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.37` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - Only the version changes. No page comes and no page goes.
- **The tests.** `cargo xtask ci` passes. The complete browser tests in Chromium, Firefox and
  WebKit pass: 1 382, with 13 skipped. The tests of the share service and of `share` pass.

The release `0.1.0-alpha.37` is published on 2026-12-26 (run 51903586168, the tag
on 20b38bcf). It has the card of a table with what the table is for
first (D972), its columns and a query to copy (D969), and the tables that a foreign key
joins with it (D973), in `36b`, and a map of a commit that does not copy the media of the
repository (D971), in `13a`. It adds no crate. The map data keeps format 10 and the
snapshot keeps version 19: only the local server gives this data (D966).

- **How sure the lists are.** Compared with PostgreSQL 18, which ran the same migrations of
  four Rust apps with 197 tables: 194 lists of columns were the same, 3 said that they can
  be incomplete, and none was wrong. Each copied query ran. The foreign keys were the same
  for all 197 tables.
- **The size.** The style and the script have 215 135 bytes in the mode `local`, as in
  `0.1.0-alpha.36`. `/differs.js` and `/differs.css` have 19 648 bytes, with a limit of
  20 500 (D973).
- **The time.** On a generated repository with 5 000 PHP files and 300 MB of other files
  (I16): "Different now" 2.4 s before and 1.7 s after, `open --since` 2.9 s and 2.2 s, a
  commit with the hook and a file that is not staged 3.1 s and 2.5 s, `check` 1.1 s and
  1.0 s.
- **Texts.** The README, the guide and `llms.txt` say that the columns, the query and the
  foreign keys are for Rust with SQL only, and that CakePHP and Laravel do not have them.
- **A repository on `0.1.0-alpha.36`.** The local builds of the two versions, which act as
  release builds (`IKARITA_TEST_RELEASE_BUILD`), ran on each example that
  `0.1.0-alpha.36` can read (189 of 195).
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.36` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - Only the version changes. No page comes and no page goes.
- **An older share.** The test of the older shares gives the view of `0.1.0-alpha.36` the
  file `snapshot-19.json`.

The release `0.1.0-alpha.36` is published on 2026-12-26 (run 51898786515, the tag
on 620288ab). It has the addresses to check for Rails and one closed
row for the approximate addresses of each framework (`33h`, D950 to D959). It adds no
crate. The map data keeps format 10 and the snapshot has version 19 (D959).

- **How sure the list of Rails is.** A random sample of five public apps, read by hand: 79
  of 80 exact pairs of a file and an address are correct, and 25 of 40 approximate ones.
- **The size.** The style and the script have 215 135 bytes in the mode `local`. The
  limit is 216 000 bytes (D941). The data of `example-fleet` has 271 871 bytes, with a limit
  of 285 000.
- **The time.** The release build of `ikarita open` on mastodon, a Rails app with 754
  routes, on a quiet computer, five runs each in turn: 0.1.0-alpha.35 takes 1.09 s and
  0.1.0-alpha.36 takes 1.46 s (the middle values).
- **A fault found in the last look.** The card of a change in the Rails workshop named 13
  addresses for a model, and the picture said `no line here`. The picture hides some lines,
  and the page did not look for them. The same fault was in Go, CakePHP, Laravel and Rust.
  A comparison of up to 38 files of each of seven examples: 27 more files have their line,
  and no file lost one.
- **Texts.** The README and the guide say that Rails has the addresses to check, and that
  it does not have the way of one address, what is different for it and the place that
  makes a table.
- **A repository on `0.1.0-alpha.35`.** The local builds of the two versions, which act as
  release builds (`IKARITA_TEST_RELEASE_BUILD`), ran on each example that
  `0.1.0-alpha.35` can read (189 of 195).
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.35` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - In 181 examples only the version changes. The other 8 have a Rails app: their pages get
    the section "Addresses to check". No page comes and no page goes.
- **An older share.** The views of `0.1.0-alpha.34` and `0.1.0-alpha.35` open the file
  `snapshot-18.json`.

The release `0.1.0-alpha.35` is published on 2026-12-26 (run 51886298637, the tag
on df56933d). It has what an address does now that it did not do
before and the place that makes a table (`36b`, D960 to D968), and the commit of the map
that `ikarita map` suggests (`10b`, D970). It adds no crate. The map data keeps format 10
and the snapshot keeps version 18: only the local server gives the differences (D966).

- **The size.** The style and the script have 215 252 bytes in the mode `local`. The
  limit is 216 000 bytes (D941). The files of only the local server have their own limits
  (D967).
- **Texts.** The README says which frameworks have the differences and the place of a
  table, and which do not. The guide "See a change" has a part about them.
- **A repository on `0.1.0-alpha.34`.** The local builds of the two versions, which act as
  release builds (`IKARITA_TEST_RELEASE_BUILD`), ran on each example that
  `0.1.0-alpha.34` can read (189 of 195).
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.34` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - Only the version changes. No page comes and no page goes.
- **An older share.** The test of the older shares gives the view of `0.1.0-alpha.34` the
  file `snapshot-18.json`.

The release `0.1.0-alpha.34` is published on 2026-12-26 (run 51876373905, the tag
on 4b0bac46). It has the path of a request and the addresses to
check for Next.js (`33g`, D910 to D924) and the new home page (`14e`, `30b`, D925 to
D929). It adds no crate. The map data has format 10 and the snapshot has version 18
(D940).

- **The size.** The style and the script have 215 079 bytes in the mode `local`. The
  limit is 216 000 bytes (D941).
- **The site.** The home page has the live maps of two bike workshops, in Next.js and in
  Rails. The owner said yes to it, with its first sentence as it is, on 2026-12-26, and
  asked for three changes before it goes live (D943). The
  guide "See a change" has a picture of the list of the changes, from
  `js-next-workshop`.
- **A repository on `0.1.0-alpha.33`.** The local builds of the two versions, which act as release
  builds (`IKARITA_TEST_RELEASE_BUILD`), ran on each example that `0.1.0-alpha.33` can
  read (189 of 195).
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.33` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - In the 9 examples with a Next.js app, the pages get the path of a request, the
    addresses to check and the new relations. In the others only the version changes,
    and one line of the first page that names the frameworks. No page comes and no page
    goes.
- **An older share.** The test of the older shares gives the views of
  `0.1.0-alpha.32` and `0.1.0-alpha.33` the file `snapshot-17.json`.

The release `0.1.0-alpha.33` is published on 2026-12-26 (run 51852969635, the tag
on 549f7b04). It has where and why the code changed (`36a`, D930
to D939). It adds no crate. The map data keeps format 9 and the snapshot keeps
version 17: the messages of the commits are in no snapshot (D935).

- **The size.** The style and the script have 211 267 bytes in the mode `local`. The
  limit is 211 500 bytes (D937).
- **Texts.** The README and the guide "See a change" say that the words come from the
  commit messages and never leave the computer. The guide "Use it with your agent"
  names the new rule. The page about sharing says that a map holds no commit message.
- **A repository on `0.1.0-alpha.32`.** A release build of `0.1.0-alpha.32` made the
  map of each example that it can read (188 of 194). A release build of this branch
  then ran on each.
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.32` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - Only the version changes in the maps. No page comes and no page goes. In
    `AGENTS.md` only the version and the three lines of rule 4 change.
- **An older share.** The test of the older shares gives the view of
  `0.1.0-alpha.32` the file `snapshot-17.json`, the live map that this version made
  for its site.

The release `0.1.0-alpha.32` is published on 2026-12-26 (run 51840106662, the tag
on a8c97e1f). It has the way of one address for Rust with Axum
(`35b`, D900 to D905), the first picture when several Apps answer (`33f`, D909), a
faster first picture (`12g`) and the words about an LLM (`30b`). It adds no crate.
The map data keeps format 9 and the snapshot has version 17 (D900):

- **The size.** The style and the script have 208 909 bytes in the mode `local`. The
  limit is 209 000 bytes (D906).
- **Texts.** The table of the README and the guide "Read the map" say that Rust with
  Axum has the way of one address. The home page says that ikarita itself uses no
  LLM.
- **A repository on `0.1.0-alpha.31`.** A release build of `0.1.0-alpha.31` made the
  map of each example that it can read (188 of 194). A release build of this branch
  then ran on each.
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.31` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - Only the version changes in the maps. No page comes, no page goes, and no text
    of a description is lost.

The release `0.1.0-alpha.31` is published on 2026-12-26 (run 51810857086, the tag
on 806d79dc). It has the path of a request for Rails (`33f`,
D881 to D889), the names of the tables and the words of the services for CakePHP
and Laravel (D894), the line of the file that chooses a database (D896), and two
valid forms that stopped the Ruby reader (`27a`, D895). It also has a box for each
service and store of the App (D898), the first picture of an App with its own
engine (D899), and only changed files give addresses to check (D924). It adds no
crate. The map
data keeps format 9 and the snapshot has version 16 (D897):

- **Texts.** The table of the README has a column for Rails: the path of a request
  yes, the addresses to check and the way of one address not yet. The guide "Read
  the map" names Rails in "Follow a request through an app". The picture
  `request.webp` is new, for the names of the tables. The text of the home page
  did not change.
- **A repository on an older version.** The published binary of `0.1.0-alpha.29`
  (its checksum compared) and a release build of `0.1.0-alpha.30` at 454c43e1 made
  the map of each example that they can read (180 of 186). A release build of this
  branch then ran on each.
  - `check` on the old map gives exit 1, and `check` of the older version on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails, as it must.
  - From `0.1.0-alpha.30`, only the version and the line on the path of a request
    change in 152 examples. In 11 more, the page of a database names a line of the
    settings file too. The other 16 are Ruby apps, or have one.
  - No text of a description is lost. A Rails app gets new pages for its routes,
    its settings and its views.
  - The examples `ruby-rails-services` and `ruby-rails-mounts` came later. The two
    older versions and a new release build ran on them, with the same exit codes and
    no text lost.
- **The page of the local server.** Two release builds of this branch, before and
  after the repair (29c), sent the same map in turn, 11 loads each (macOS arm64).
  The first picture of ikarita itself takes 190 ms and not 517 ms, and the one of
  `ruby-rails-workshop` 75 ms and not 178 ms.

The release `0.1.0-alpha.30` is published on 2026-12-26 (run 51802895703, the tag
on 1cb4f78b). The first commit of `main` was 454c43e1: its browser job reached the
limit of 30 minutes two times, and a Rust app with one source file showed an empty
page. Both were repaired before the tag. Before each release, open the smallest app
of each language (`tests/browser/specs/smallest.spec.js`). It has the path of a request and the addresses
to check for Rust with Axum (`33c`, `33d`) and for Go with net/http, chi, Gin,
Echo and gorilla/mux (`33e`), and the way of an address from each card (`35a`,
D890 to D892). It adds no crate. The map data keeps format 9 and the snapshot has
version 15 (D849):

- **The size.** The style and the script have 200 969 bytes in the mode `local`,
  so the limit is 204 000 bytes (D893). Code that was there two times went out
  first.
- **Texts.** The README has a table that says which app has which feature. The
  guide "Read the map" has the section "Follow a request through an app". The
  pictures `request.webp` and `change.webp` are new, for the green mark of the
  routes and the numbers of the routes. The text of the home page did not change.
- **A repository on `0.1.0-alpha.29`.** The published binary of `0.1.0-alpha.29`
  (macOS arm64, its checksum compared) made the map of each example of
  `testdata/examples/` that it can read (184 of 190), then a release build of this
  branch ran on each.
  - `check` on the old map gives exit 1, and `check` of `0.1.0-alpha.29` on the
    new map gives exit 2. After `map`, `check` gives exit 0. The example with a
    page that is not of ikarita (`committed-map-safety`) fails in both versions,
    as it must.
  - In 145 examples only the version and the line on the path of a request
    change. In 22 Go examples a line on `net/http` goes too. The other 17 are Rust
    and Go apps with routes, and the examples with an SMTP library or a new static
    folder.
  - Three examples get new pages: `SMTP`, and static folders that the program
    holds or serves. No text is lost: 110 texts in eight examples stay. In two
    examples the text of the App says that the code changed, because the App has a
    new part inside it.
- **Rust and Go have no way of an address yet.** A browser test checks that their
  pages have no field, no green mark and no button that promises one.

**What is built.** `.github/workflows/release.yml`, as
[16b](/spec/16b-tests-release.md) says ("The release" and "The workflow
file"): the jobs `prepare` (the tag, the input `service`, the view, and
in `ikarita-dev/ikarita` a successful run of the workflow `ci` for a
push of the commit), `build` (the four targets, each with its
smoke test), `seal` (`SHA256SUMS` and the attestation), `service` (the
deploy and the check of the service), `crates` (Trusted Publishing; in a
fork, `cargo publish --workspace --dry-run --locked`) and `binaries`
(the GitHub Release). The README has the sections Install (with the
binaries), Use, How it works, The share service (with Host your own
service), Known limits, The spec, Licence and Contribute.

**What was checked here, with no network publish and no deploy.**
`actionlint` 1.7 with `shellcheck` passes on `release.yml` and
`ci.yml`. `cargo publish --workspace --dry-run --locked` passes with
cargo 1.90.0, the minimum (cargo 1.89 refuses `--workspace` as
unstable): the ten crates package, build from their packages, and stop
before the upload. The scripts of the smoke test and of the archive ran
on macOS arm64 with a release build of this commit
(`IKARITA_RELEASE_VERSION`); a build from source fails the smoke test
(`ci-job-not-written`). The script of step 7 ran against a local server
of the view: it passes with the bytes of the view, and fails with one
changed byte and with an older version that the service does not serve.
The lookup of the sparse index found `0.1.0-alpha.1` of `ikarita` and
`ikarita-model`, and not `0.1.0-alpha.2`. The check of the CI
(`.github/release/ci-passed.sh`) ran read-only against the API of
GitHub: it passes for a commit with a successful run of `ci.yml`
(`05da77a`), and stops for a commit whose run still runs (`0b5b083` at
that time), whose run failed (`79b752d`) and that has no run
(`6d1b23e`); with another repository it prints its notice and passes.

**The check in a fork (the owner).** Use a version that is never
released, for example `0.1.0-test.1` (a pre-release, so the release of
the fork is marked as one):

1. Fork `ikarita-dev/ikarita` to a personal account, with all branches.
   In the fork, enable Actions.
2. In a Cloudflare account for tests: create the R2 bucket
   `ikarita-shares` (`npx wrangler r2 bucket create ikarita-shares`), and
   an API token with the template "Edit Cloudflare Workers" for that
   account. The test service is then
   `https://ikarita-share.<subdomain>.workers.dev`, where `<subdomain>`
   is the `workers.dev` subdomain of the account (Workers, Settings).
3. In the fork, Settings, Environments: create `release` (a required
   reviewer is optional for the test). Add the secret
   `CLOUDFLARE_API_TOKEN` (the token of step 2). Add the variable
   `CLOUDFLARE_ACCOUNT_ID` only when the token reaches more than one
   account. Leave `REPORT_ADDRESS` unset. No trusted publisher and no
   crates.io token: in a fork, step 8 is a dry run.
4. In a clone of the fork, on a new branch from `development`: set the
   test version (step 1 of 16b: `[workspace.package] version` and the
   `=<version>` of each crate of the workspace, then `cargo update
   --workspace`), run `cargo xtask view <version>`, commit the version,
   `Cargo.lock`, `share-service/assets/v/<version>/` and
   `share-service/assets/site/`, and push the branch to the fork.
5. Push the tag `v<version>` of that commit to the fork. The run that the
   tag starts uses the default service `https://ikarita.dev` and stops
   at the deploy (the token cannot reach that domain); cancel it, or
   approve nothing. Then in the fork, Actions, `release`, "Run
   workflow": choose the tag `v<version>`, and give the input `service`
   the address of step 2.
6. Approve the job `service`, then the job `crates`. In the fork, the
   job `prepare` prints a notice that it does not check the CI. The run
   passes when each job is green: the four smoke tests, `SHA256SUMS` and the
   attestation, the deploy, the check of the view, the dry run of the
   publish, and the GitHub Release `v<version>` of the fork with the four
   archives, `SHA256SUMS` and `ikarita-<version>.sigstore.jsonl`.
7. Afterwards, delete the release and the tag in the fork, and the test
   Worker and bucket in Cloudflare, or keep them for the next test.

**The real release (the owner), after the check.**

1. On crates.io, for each of the ten crates (`ikarita-model`, the three
   readers, `ikarita-core`, `ikarita-exec`, `ikarita-git`,
   `ikarita-view`, `ikarita-share`, `ikarita`), add a trusted publisher:
   GitHub, owner `ikarita-dev`, repository `ikarita`, workflow
   `release.yml`, environment `release`. All ten exist since
   `0.1.0-alpha.1`. The two crates that `0.1.0-alpha.5` adds
   (`ikarita-jsonc`, `ikarita-reader-js`) get theirs after their first
   publish by hand ("A new crate" of 16b).
2. In Cloudflare: the zone `ikarita.dev` in the account; the R2 bucket
   `ikarita-shares` with the lifecycle rule
   (`npx wrangler r2 bucket lifecycle add ikarita-shares expire-shares shares/ --expire-days 91`);
   an API token that can edit Workers and the routes and custom domains
   of the zone.
3. In `ikarita-dev/ikarita`, Settings, Environments: `release` with the
   owner as required reviewer and a deployment rule for tags `v*`; the
   secret `CLOUDFLARE_API_TOKEN`; the variable `REPORT_ADDRESS` =
   `report@ikarita.dev` (and `CLOUDFLARE_ACCOUNT_ID` if needed).
4. Steps 1 to 4 of 16b: set the version, `cargo xtask view <version>`,
   commit and merge into `development` and `main`, CI green, push the tag
   `v<version>`. The job `prepare` stops when the CI of that commit has
   not passed yet; then run the release again by hand on the tag after
   it passed. Approve the deploy, then the publish of the crates.
5. In the same commit as step 1 of 16b, the README changes for the
   published version: the install line names the new version; "Status"
   and the description of the front matter no longer say that alpha.2 is
   unpublished, and drop the marks "alpha.2" that the version makes
   true; "The share service" no longer says that `ikarita.dev` is not
   deployed; then `cargo xtask readme --write`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
