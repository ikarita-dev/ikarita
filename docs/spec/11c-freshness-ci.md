---
type: Spec
title: "ikarita v0 spec — freshness: the CI job, the versions and the tests"
description: "Specifies the CI job file for GitHub Actions, the versions of a map and the rule that a map never goes back to an older tool, the local files of the tool in a clone, and the tests of freshness."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T12:30:00+09:00" }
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
# Written by ikarita. ikarita changes only the line IKARITA_VERSION. It checks that docs/ikarita/ is the map of the code.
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
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/ikarita
          key: ikarita-${{ env.IKARITA_VERSION }}-${{ runner.os }}-${{ runner.arch }}
      - name: Install ikarita
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install ikarita --locked --version "$IKARITA_VERSION"
      - name: Check the map
        run: ikarita check
```

When the repository has a Go module, the tool puts this step directly
before "Check the map". `<go.mod>` is the path from the root of the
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
- **A checkout of the last commit only** (the default depth 1) is
  sufficient, because the map depends only on the code of the commit
  (D69). `persist-credentials: false` keeps the token out of the clone.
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
  toolchain that is not installed harmless: `check` runs only
  `cargo metadata`.
- CI does not repair (D68): the job has no write permission.

When the tool writes the file again: only when the file exists, is a
regular file with no symbolic link on its path, and its first line is
the first line above. Then it changes only the value of the line
`IKARITA_VERSION` (versions, below); when that write fails, `map` stops
with `write-failed`, exit 2, after it wrote the map. The tool writes the file only at
the setup, so after a person deleted it the tool never writes it again.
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

**The CI job file in the index (the hook).** `.github/workflows/ikarita.yml`
is the only path outside `docs/ikarita/` that the hook changes in an
index, and the hook never stages an unstaged edit of the person: it never
runs `git add` on that file. It reads the blob of the file in the index
(`git ls-files -s`, then `git cat-file blob`), changes only the line
`IKARITA_VERSION` (when the first line is the first line of the tool),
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

The messages `tool-older`, `version-raised` and `map-older` of `10d`:

```text
ikarita: the map was made by ikarita 0.3.0, and this is ikarita 0.2.1. Install ikarita 0.3.0 or later: cargo install ikarita --locked
ikarita: the map now has the version 0.3.0 (it had 0.2.1). The CI job file installs 0.3.0.
ikarita: the map was made by ikarita 0.2.1, and this is ikarita 0.3.0. Run "ikarita map" and commit to update the map.
```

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
  moved, no write, `hooks-missing` at each run, the commit passes), a
  hook that only names a manager (kept), the state that an earlier
  version left with the pre-commit framework in migration mode (the
  kept script of the framework moves to `<event>.1`, and the commit
  passes with a current map); a held lock of the installation (no move,
  the warning, and the next run installs and removes the lock file);
  two binaries in turn (no write again; the script names the entry of
  the `PATH`), and a script whose binary is gone (written again).
- The check of the hooks (D121): with `core.hooksPath` and no line, one
  warning for each event at each run of `map`, `check`, `open` and
  `share`, none of `hook`, `skill` and `unshare`, and none with `CI=true`
  or `GITHUB_ACTIONS=true`; the line added to a plain hook, to
  `.husky/<event>`, to each of `lefthook.yml`, `lefthook.yaml`,
  `.lefthook.yml` and `.lefthook.yaml`, and to `.pre-commit-config.yaml`
  ends the warning; the line of an earlier version with no guard, and a
  comment with the line, still warn; the line in `lefthook-local.yml`,
  `.config/lefthook.yml`, `.lefthook.toml` and `lefthook.json` ends the
  warning; a FIFO as a hook or as a file of husky makes no wait; with no
  `ikarita` on the `PATH`, a commit through the guarded line prints
  `hook-no-tool` and passes; a hook that the user cannot run still warns;
  `map --json` and `check --json` report `hooks` and `hooksMissing`.
- The hook adds only files of ikarita: a foreign file in
  `docs/ikarita/` stays out of the commit, and a page that is in the
  working folder but not in the index goes into the commit.
- The setup lines, the CI job file for a Rust, a Go and a mixed repository
  (byte for byte), a deleted CI job file (not written again), and each row
  of the table of versions. A raise in the hook with an unstaged edit of
  the CI job file, for a commit, a commit of paths, a replaced merge and a
  replaced cherry-pick: the edit stays unstaged and out of the commit.
- The first `map` with `CI=true`: the map and the CI job file are
  written, no hook and no merge setting, and the one line
  `hooks-skipped-ci` (`11b`).
- The `go` version of the CI job file: `1.22` against `1.22.1`, `1.23rc1`
  against `1.23`, a `go.mod` with no `go` line, and a path with a space.
- `ikarita hook <event> --json` gives one JSON document and exits 0, also
  at a failure (`10d`).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D68 | The CI job file |
| D69 | The CI job file (depth 1); The local files |
| D70 | The CI job file |
| D107 | The CI job file (other hosts) |
| D113 | The versions |
| D120, D121, D122 | Tests |
| D154 | The versions |
| D155 | The CI job file |
| D157 | The versions (SemVer 2.0 and its order) |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The command runner](/spec/03e-command-runner.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The compared point](/spec/13a-compared-point.md)
