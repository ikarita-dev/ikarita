---
type: Spec
title: "ikarita v0 spec — freshness: the CI job, the versions and the tests"
description: "Specifies the CI job file for GitHub Actions, the versions of a map and the rule that a map never goes back to an older tool, a release build and a build from source, the local files of the tool in a clone, and the tests of freshness."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T02:05:56+09:00" }
---

This file specifies the CI job file that the first map writes (D68, D70),
the versions of a map, the local files of the tool in a clone, and the
tests of freshness. The hooks are in
[Freshness: the hooks](/spec/11a-freshness-hooks.md); their installation
and the setup are in [Freshness: the setup](/spec/11b-freshness-setup.md).

# The CI job file

The path is `.github/workflows/ikarita.yml` (D70, D68). The exact content
for a repository with no Go module, written by ikarita 0.1.0:

```yaml
# Written by ikarita. When you did not change this file, ikarita writes it again at a new version; else it changes only the line IKARITA_VERSION. It checks that docs/ikarita/ is the map of the code, and it names each changed part with no description.
name: ikarita
on:
  push:
  pull_request:
permissions:
  contents: read
jobs:
  check:
    name: ikarita check
    runs-on: ubuntu-latest
    timeout-minutes: 30
    env:
      IKARITA_VERSION: "0.1.0"
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: ${{ github.event_name == 'pull_request' && 2 || 0 }}
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/ikarita
          key: ikarita-${{ env.IKARITA_VERSION }}-${{ runner.os }}-${{ runner.arch }}
      - name: Install ikarita
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install ikarita --locked --version "$IKARITA_VERSION"
      - name: Check the map and the descriptions
        env:
          IKARITA_BASE: ${{ github.event_name == 'pull_request' && 'HEAD^1' || github.event.before }}
          IKARITA_DESCRIPTIONS: ${{ vars.IKARITA_DESCRIPTIONS }}
        run: ikarita check
```

When the repository has a Go module, the tool puts this step directly
before "Check the map and the descriptions". `<go.mod>` is the path from the root of the
`go.mod` whose `go` line has the highest version, the first in byte order
of the path for equal versions:

1. A version is compared by the numbers of `x.y.z`, number by number; a
   missing number is 0 (`1.22` is `1.22.0`).
2. A version with a pre-release (for example `1.23rc1`) is lower than the
   release with the same numbers (`1.23.0`); two pre-releases of the same
   numbers compare by the bytes of their text.
3. A `go.mod` with no `go` line counts as `1.16`.

The path is written as a YAML string in double quotes, with `\` and `"`
escaped as `\\` and `\"`:

```yaml
      - uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0
        with:
          go-version-file: "tools/sync/go.mod"
          cache: false
```

The reasons:

- **Actions pinned by the full commit hash**, with the tag in a comment. A
  tag can move to different code; a hash cannot. The hashes are constants
  of each release of ikarita, and a tool such as Dependabot can update
  them.
- **The checkout has the base of the change** (D343). The map depends
  only on the code of the commit (D69), but the rule of the descriptions
  (D342) needs the commit before the change. For a pull request, GitHub
  checks out a merge commit of the pull request into its base branch:
  `fetch-depth: 2` gives its first parent, `HEAD^1`, so the change is
  exactly the change of the pull request. For a push, the base is
  `github.event.before`, which can be many commits back: `fetch-depth: 0`
  gives the whole history. The expression is `pull_request && 2 || 0`,
  not `push && 0 || 2`: in an expression of GitHub, `0` is false, so the
  second form always gives `2`. A push that makes a new branch has a
  `before` of only `0`, and another event has none: then `check` prints
  why it did not check the descriptions, and does not fail on them
  (`10b`). `persist-credentials: false` keeps the token out of the clone;
  the job fetches nothing after the checkout.
- **The mode comes from a variable of the repository**
  (`vars.IKARITA_DESCRIPTIONS`, empty when it is not set). A team that
  wants a warning in place of a failure sets the variable to `warn` in
  the settings of the repository on GitHub, and the file stays the file
  of the tool, which the next version can write again.
- **`cargo install --locked` from crates.io**, not a downloaded binary (D155). A
  version on crates.io never changes, and cargo checks the hash of each
  crate. A pinned SHA-256 of a release binary is not possible: the tool
  cannot know the hash of its own release without the network, and a
  hash file in the same release adds no trust. The build takes some
  minutes one time; the cache makes the next runs fast.
- **`cargo` and `go` on the runner.** The GitHub runner `ubuntu-latest`
  has Rust and cargo, so the installation works also for a Go repository.
  It also has a Go, which can be older than the `go` line of the module;
  `setup-go` installs the version that the module names, because the tool
  runs `go` with `GOTOOLCHAIN=local`
  ([The command runner](/spec/03e-command-runner.md)).
  `RUSTUP_TOOLCHAIN: stable` makes a `rust-toolchain.toml` that names a
  toolchain that is not installed harmless: only `cargo install` runs
  there. `check` runs no `cargo` (D986).
- CI does not repair (D68): the job has no write permission.

The second CI job file, `.github/workflows/ikarita-comment.yml`, exists only after
`ikarita comment --on` ([37b](/spec/37b-comment-command.md)). A raise of the version changes its line
`IKARITA_VERSION` too, in the same places and with the same rules.

When the tool writes the file again: only when the file exists, is a
regular file with no symbolic link on its path, and its first line is
the first line above or the first line of the older text (below), and
only at a raise of the version (versions, below). Then, when the file is
exactly the older text for its own version and its own `go.mod`, the
tool writes the text above for its version and that `go.mod` (D343).
Else it changes only the value of the line `IKARITA_VERSION`, and keeps
each edit of the person. When that write fails, `map` stops with
`write-failed`, exit 2, after it wrote the map.

**The older text** is the text that 0.1.0-alpha.2 to 0.1.0-alpha.8
wrote: the text above with the first line
`# Written by ikarita. ikarita changes only the line IKARITA_VERSION. It checks that docs/ikarita/ is the map of the code.`,
no line `fetch-depth`, and the last step `- name: Check the map` with only
`run: ikarita check`. So a repository of an older version gets the
base of the change at its first raise to this version, by `map` or by
the hook, and its CI checks the descriptions from then on. The tool writes the file only at
the setup, so after a person deleted it the tool never writes it again.
A build from source writes no file; the first release build that adopts
its map does the setup of the file then (builds, below).
The file is written also when the repository is not on GitHub (D70). A job
file for other hosts is after v0 (D107).

# The versions

- Each page has the key `x-ikarita-format: "1"` (D113). `README.md` also
  has `x-ikarita-version: "<version of the tool>"`, for example `"0.1.0"` (D154).
  A version is a version of SemVer 2.0 (D157): `MAJOR.MINOR.PATCH`, an
  optional `-<pre-release>` (for example `0.1.0-alpha.1`) and an optional
  `+<build>`. Two versions compare by the rules of SemVer 2.0 §11, so a
  pre-release is lower than its release, and the build part has no
  effect on the order. The one limit of size: each of `MAJOR`, `MINOR`
  and `PATCH` is at most 18446744073709551615 (2^64 − 1); a numeric
  identifier of the pre-release has no limit. The tool
  reads the version only from that one line, with double quotes and
  nothing else on it; a key in any other form stops `map`, `check` and
  the hook with `version-unreadable` (`10b`, `map`, step 2), and nothing
  is written. A version that the line gives exactly and that does not
  parse is newer than the tool.
- The version of a map only goes up:

| Command | Tool older than the map | Tool equal | Tool newer than the map |
| --- | --- | --- | --- |
| `map` | Writes nothing; exit 2; `tool-older` | Writes the map | Writes the map with its version; changes the line `IKARITA_VERSION` of the CI job file; `version-raised` |
| `hook` | The failure line of `tool-older` (`11a`); the commit passes | Makes the map | As `map` (the file of the working folder), and also changes the same line in the CI job file of the index of the commit (below), so that the commit and its CI job agree |
| `check` | Exit 2; `tool-older` | Compares the pages | Exit 1; `map-older` |
| `open` | Writes the page; no message | Writes the page | Writes the page; the note `map-older`, and the legend of the page says it (D497) |

**The CI job file in the index (the hook).** `.github/workflows/ikarita.yml`,
`AGENTS.md` and `CLAUDE.md` (D340, `11a`) are the only paths outside
`docs/ikarita/` that the hook changes in an index, and the hook never
stages an unstaged edit of the person: it never runs `git add` on these
files. It reads the blob of the CI job file in the index
(`git ls-files -s`, then `git cat-file blob`), makes the change of the
raise above (the text of the tool for an older text that nobody
changed, else only the line `IKARITA_VERSION`; only when the first line
is a first line of the tool),
writes the new blob (`git hash-object -w --no-filters`) and puts it in
the index with the same mode (`git update-index --cacheinfo`). An index
with no regular file at that path (no file, a link, a conflict) does not
change. The file of the working folder gets the same line as with
`map`, and keeps each other edit of the person, which stays unstaged.
So a commit of other paths (`git commit <paths>`), a replaced merge and
a replaced cherry-pick hold the CI job file of the index with the raised
line, and nothing else of the working folder (tested). After the commit,
`post-commit` gives the real index the file of `HEAD` when the two differ
only by that line (`11a`, post-commit, step 1).

The messages `tool-older`, `version-raised`, `map-older` and
`version-kept` of `10d`. The repair of `tool-older` names the version
without its build part, which cargo cannot install; for a map with the
mark (builds, below) the message says so:

```text
ikarita: the map was made by ikarita 0.3.0, and this is ikarita 0.2.1. Install ikarita 0.3.0 or later: cargo install ikarita --locked
ikarita: the map was made by ikarita 0.3.0-rc.1+source, a build from source that crates.io can lack, and this is ikarita 0.2.1. Install ikarita 0.3.0-rc.1 or later: cargo install ikarita --locked --version 0.3.0-rc.1
ikarita: the map now has the version 0.3.0 (it had 0.2.1). The CI job file installs 0.3.0.
ikarita: the map was made by ikarita 0.2.1, and this is ikarita 0.3.0. Run "ikarita map" and commit to update the map.
ikarita: the map keeps the version 0.2.1: this build of ikarita (0.3.0) is not a release, so it raises no version.
```

# The builds

A **release build** is a build of the published package: `cargo install
ikarita` from crates.io, a vendored copy of the package, and the binaries
of the release workflow. Each other build is a **build from source**: a
clone, `cargo install --path`, `cargo install --git` (D161). The
version of a build from source can be missing from crates.io, so a CI job
file or a `tool-older` repair with that version cannot work.

How a build knows: the build script `build.rs` of the package `ikarita`
sets the `cfg` `release_build` when the folder of the package has the file
`Cargo.toml.orig`, or when the variable `IKARITA_RELEASE_VERSION` is the
version of the package. Cargo writes `Cargo.toml.orig` into each package
that `cargo package` and `cargo publish` make, with or without git
(tested with cargo 1.99: `.cargo_vcs_info.json` is missing from a
package made outside git, so it is not a mark). Git never tracks
`Cargo.toml.orig` in this repository (`cargo xtask mark`, `16a`). The
release workflow builds its binaries from the commit, not from the
package, so step 5 sets `IKARITA_RELEASE_VERSION` (`16b`). The tests run
the binary, a build from source, with `IKARITA_TEST_RELEASE_BUILD=1`,
which makes it act as a release build; the variable can only give the
behaviour of a release build. `ikarita --version` is the same for both
builds.

The version that a run gives the map (`map`, the hook, and the pages that
`check` compares):

| Map | Release build | Build from source |
| --- | --- | --- |
| no map, or no key | the version of the tool | the version of the tool without its build part, then `+source` (for example `0.1.0-alpha.2+source`) |
| older than the tool | the version of the tool; `version-raised` (the table of versions) | the version of the map as written, no change to the CI job file; `map` prints `version-kept`, the hook prints nothing; `check` compares the pages with that version and does not print `map-older`; nor does `open` |
| same order as the tool | the version of the tool | the version of the map as written |
| newer than the tool, or unreadable | `tool-older`, `version-unreadable` | the same |

The mark is the build identifier `source` in the build part of the
version. It has no effect on the order (D157), so `0.1.0+source` and
`0.1.0` are the same version for `tool-older`, `map-older` and the
table of versions. A build from source never writes a mark into a map
that has a version: a map with the mark was made by a build from source,
and no release build ran on it since.

**The first release build after a build from source.** When a release
build runs on a map whose version has the mark, and the map is not newer
than the tool, it **adopts** the map: the map gets the version of the
tool with no mark (also when the order is the same, so for this rule the
build part counts), and the tool writes the CI job file as the first map
does: only when no file has the path `.github/workflows/ikarita.yml`; a
different file there gives `ci-job-not-written`. So a deleted file is
written again only when the map has the mark: after a release build
wrote the file, a build from source never puts the mark back. With an
older map, the raise also happens (`version-raised`). The exact
condition, for `map` and for the hook:

1. the build is a release build;
2. the version of the map is read exactly, has the mark, and is not newer
   than the tool;
3. no file, link or folder is at the path of the CI job file in the
   working folder.

`map` writes the file (with `--dry-run`, the action `ci-job-written`
with `done` false), prints the line of the setup, and the last line of
the text output names the file. The hook writes the file in the working
folder only, never in an index, with the line
`ikarita: wrote .github/workflows/ikarita.yml; commit it, and CI checks the map at each push and pull request.`
(the code `setup`): the file stays untracked, and the person commits it.
A failure of the write is the warning `write-failed`, and the command or
the commit goes on.

The first map of a build from source writes the map with the mark,
installs the hooks and sets the merge setting as a release build, writes
no CI job file, and prints
`ikarita: did not write .github/workflows/ikarita.yml: this build of ikarita is not a release, and crates.io can lack its version. The first release build that runs here writes it.`
with the action `ci-job-not-written`. The hook scripts do not depend on
the build: they call `ikarita` from the `PATH` first, then the stored
path (`11b`), so after the person installs a release build on the
`PATH`, the hooks run it.

# The local files of the tool in a clone

They are inside the git folder, so they are never committed:

| Path | Content |
| --- | --- |
| `<git common dir>/ikarita/looks`, `<git common dir>/ikarita/cache/` | The change view ([The compared point](/spec/13a-compared-point.md)) |
| `<git dir of the worktree>/ikarita-merge` | The record of `pre-merge-commit` (`11a`) |

`<git common dir>` is `git rev-parse --path-format=absolute --git-common-dir`.
The tool writes the record of `pre-merge-commit` with a temporary file
and a rename, reads it only when it is a regular file, and deletes it at
each `post-merge`.

# Tests

Freshness is tested in the repository of ikarita with real git
repositories that the tests make in a temporary folder:

- Each test runs the built binary, with `GIT_CONFIG_GLOBAL=/dev/null`,
  `GIT_CONFIG_NOSYSTEM=1` and a fixed author, so that the setting of the
  developer has no effect. The repository is a small example of
  [Example repositories](/spec/03b-example-repositories.md).
- Each row of the table of git events (`11a`) is one test. It makes the
  event, then checks that the map of the new commit is the map of its code
  (or that it is not, for the rows of the guard) and the output of
  `git status --short`.
- Each case of the merge table
  ([Freshness: merges](/spec/11d-freshness-merges.md)) is two tests: with the driver, and
  in a clone with no setting; and for each conflict the repair of three
  steps.
- Each git fact of `11a` is one test, so a change of git shows.
- The installation: no hook; a kept shell hook; a kept formatter (the map
  is of the formatted files); a kept hook that fails (the commit stops
  with its code); a hook manager that writes its hook again and runs the
  saved ikarita script (no loop); a kept `post-commit` hook that adds a
  note and a kept `post-merge` hook that pushes (both of the replaced
  commit); a kept hook that commits in another repository (that commit
  gets its map); `core.hooksPath` relative, absolute and
  global (no write); a second worktree; a commit in a
  sub-folder; `ikarita` not on the `PATH`, with and without the binary at
  `<path>`; the script of the pre-commit framework, of lefthook and of
  husky 4 in `.git/hooks` (simulated with their real markers: never
  moved, no write, the line `hooks-missing` at each run, the commit passes), a
  hook that only names a manager (kept), the state that an earlier
  version left with the pre-commit framework in migration mode (the
  kept script of the framework moves to `<event>.1`, and the commit
  passes with a current map); a held lock of the installation (no move,
  the warning, and the next run installs and removes the lock file);
  two binaries in turn (no write again; the script names the entry of
  the `PATH`), and a script whose binary is gone (written again).
- The check of the hooks (D121, D188): with `core.hooksPath` and no
  line, one short line `hooks-missing` at each run of `map` and `check`,
  none of `open`, `share`, `hook`, `skill` and `unshare`, and none with
  `CI=true` or `GITHUB_ACTIONS=true`; `ikarita hooks` gives the line to
  add for each event (`hook-line-needed`) and exits 1; the line added to a plain hook, to
  `.husky/<event>`, to each of `lefthook.yml`, `lefthook.yaml`,
  `.lefthook.yml` and `.lefthook.yaml`, and the item of `repos:` added
  to `.pre-commit-config.yaml`, ends the warning; the line of an earlier
  version with no guard, a comment with the line or the item, and the
  older item of the pre-commit framework (`entry: |` with the line)
  still warn; the line in `lefthook-local.yml`,
  `.config/lefthook.yml`, `.lefthook.toml` and `lefthook.json` ends the
  warning; a FIFO as a hook or as a file of husky makes no wait; with no
  `ikarita` on the `PATH`, a commit through the guarded line prints
  `hook-no-tool` one time and passes; the text of `hook-line-needed` added
  as a person does in the real pre-commit framework and the real
  lefthook (when the program is on the `PATH`, `16b`): a commit, a
  commit with no `ikarita` on the `PATH` (one line `hook-no-tool`) and a
  true merge pass, and each commit has the right map; a hook that the
  user cannot run still warns;
  `map --json` and `check --json` report `hooks` and `hooksMissing`.
- The command `hooks` with a shared folder (D189, `tests/freshness/shared.rs`):
  `~/.githooks` of `core.hooksPath` gets the four shared scripts, the
  hook of the person moves to `before-ikarita/` and still runs at each
  commit, a second run changes no byte and prints only its result, and
  `map` and `check` then print nothing; no other command writes there.
  In a git repository with no map (a commit and a true merge) and in a
  folder that is not a git repository (each script run by hand), the
  scripts exit 0, print nothing, write no file and start no program of
  ikarita (a fake `ikarita` on the `PATH` and at `<path>` records each
  start). Without `core.hooksPath`, `hooks` installs into `.git/hooks`.
- The hook adds only files of ikarita: a foreign file in
  `docs/ikarita/` stays out of the commit, and a page that is in the
  working folder but not in the index goes into the commit.
- The setup lines, the CI job file for a Rust, a Go and a mixed repository
  (byte for byte), a deleted CI job file (not written again), and each row
  of the table of versions. A raise in the hook with an unstaged edit of
  the CI job file, for a commit, a commit of paths, a replaced merge and a
  replaced cherry-pick: the edit stays unstaged and out of the commit.
- The builds (D161): the first map of a build from source (the mark, no
  CI job file, the hooks, the text of `--dry-run`); a build from source
  on an older map (no raise by `map` or the hook, `version-kept`, `check`
  passes); a release build that adopts a map with the mark of the same
  order (`check` exit 1 before, `--dry-run`, the file written, a later
  delete stays) and of an older version (raise and file); the hook that
  adopts (the file untracked, the commit with the version of the tool);
  a deleted file after a build from source on a map of a release build
  (not written); a different file at the path (not written over); a
  newer map with the mark (`tool-older` with the version without the
  build part). The rule of the stamp is tested on its own for each row.
- The first `map` with `CI=true`: the map and the CI job file are
  written, no hook and no merge setting, and the one line
  `hooks-skipped-ci` (`11b`).
- The CI job file of an older version (D343): at a raise by `map` and
  by the hook (a commit and a commit of paths), an older file that nobody
  changed becomes the text above; a changed older file only gets the
  line of the version (`tests/freshness/job_upgrade.rs`). The text of
  the file for each event is the text above, byte for byte; the base
  that it gives is tested in `10b` (`check --base`, the variable
  `IKARITA_BASE`, a zero base, a base that the clone does not have).
- The `go` version of the CI job file: `1.22` against `1.22.1`, `1.23rc1`
  against `1.23`, a `go.mod` with no `go` line, and a path with a space.
- `ikarita hook <event> --json` gives one JSON document and exits 0, also
  at a failure (`10d`).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D68 | The CI job file |
| D69 | The CI job file (the map needs no history); The local files |
| D70 | The CI job file |
| D107 | The CI job file (other hosts) |
| D113 | The versions |
| D120, D121, D122 | Tests |
| D154 | The versions |
| D155 | The CI job file |
| D157 | The versions (SemVer 2.0 and its order) |
| D161 | The builds |
| D340 | The CI job file in the index (the hook) |
| D342, D343 | The CI job file (the base, the mode, the older text) |
| D497 | The versions (`open`); The builds |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The command runner](/spec/03e-command-runner.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The compared point](/spec/13a-compared-point.md)
