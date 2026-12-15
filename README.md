---
type: Readme
title: ikarita
description: "ikarita: the map of your code. A command-line tool that writes an always-current map of the architecture of one Rust or Go repository into the repository, and checks in CI that the map is current. Alpha: map and check are published; the hooks, the skill, the interactive page and sharing come in 0.1.0-alpha.2."
tags: [ikarita, readme]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T00:50:00+09:00" }
---

# ikarita

**ikarita: the map of your code.** "Ikarita" is the Kinyarwanda word for
"map".

Agents write code faster than a person can read it. ikarita reads one Rust
or Go repository and writes a map of its architecture into the repository,
in `docs/ikarita/`: one markdown page for each part, with its description,
its files and its relations to the other parts. The map is made from the
code, so it is always current. CI checks that the committed map is the map
of the code.

## Status

**Alpha.** The published version, `0.1.0-alpha.1`, has the commands
`map` and `check`. The next version, `0.1.0-alpha.2`, is not published
yet. It adds what this README marks with "alpha.2": the git hooks that
keep the map current, the replacement of a merge, cherry-pick or revert
commit, the CI job file, the merge driver, `ikarita skill`,
`ikarita open`, the interactive page, and sharing: `ikarita share` and
`ikarita unshare`. Sharing is in development: the share service at
`https://ikarita.dev` is not deployed yet, so a share needs a service of
your own (`--service`).

## Install

```sh
cargo install ikarita --locked --version 0.1.0-alpha.1
```

ikarita needs git 2.31 or later. For a Rust repository it needs `cargo`;
for a Go repository it needs `go`.

## Use

Run the commands inside a git repository:

```sh
ikarita map                     # write the map to docs/ikarita/
ikarita map --dry-run           # see which pages would change; write nothing
ikarita map --json --dry-run    # the map data as JSON, for an agent
ikarita check                   # exit 1 when docs/ikarita/ is not current
ikarita open                    # alpha.2: the interactive map in the browser
ikarita open --out map.html     # alpha.2: the same page as a file to send
ikarita share --days 7          # alpha.2: a locked link that stops in 7 days
ikarita unshare <link>          # alpha.2: delete that link now
ikarita skill                   # alpha.2: install the skill for an agent
```

Commit `docs/ikarita/` with the code. Do not edit it by hand. In CI, run
`ikarita check`: it fails when the map is not the map of the code. Run
`ikarita --help` and `ikarita <command> --help` for each option.

`ikarita open` writes one page that holds everything (no network) in
the cache folder of the user and opens it in the browser.
`ikarita share` sends the same snapshot to a share service, locked on
your computer, and prints a link; the key is only in the part of the link
after `#`, so the service cannot read the map. Each person who has the
complete link can open the map until the link stops (30 days by default,
at most 90). Only the computer that made a share can delete it early:
`ikarita share --list` shows its shares. `share` and `unshare` are the
only commands that use the network.
`ikarita skill` writes a skill that tells an agent how to read and keep
the map, one time for each user.

### The first map sets up the repository (alpha.2)

The first `ikarita map` in a repository also does these steps:

- It installs four git hooks in `.git/hooks`: `pre-commit`,
  `pre-merge-commit`, `post-commit` and `post-merge`. They write the map
  again at each commit and merge, so run no `ikarita map` before a
  commit. A hook never stops a commit. A hook that was there moves to
  `.git/hooks/before-ikarita/` and still runs. Each other clone gets the
  hooks at its first `map`, `check` or `open`. With `core.hooksPath`, or
  with the script of a hook manager (husky, lefthook, the pre-commit
  framework), ikarita writes no hook: at each run it prints the line to
  add to the hook of the repository (for the pre-commit framework, an
  item of `repos:` in `.pre-commit-config.yaml`).
- It sets the merge driver `ikarita` in the git setting of the clone. At
  a merge, a map page keeps the version of the current branch, and the
  hook makes the map of the merge.
- It writes `.github/workflows/ikarita.yml`, a CI job that runs
  `ikarita check` at each push and pull request. Commit it.

### When a hook replaces a commit (alpha.2)

At a merge, a cherry-pick or a revert, git makes the commit before the
hook can add the map. So the hook replaces that new commit with the same
commit plus the map: the same parents, message, author, committer and
signing key. It prints
`ikarita: the map was added to the commit <old>; it is now <new>.`
The commit exists only in your clone at that time, so no shared history
changes. When ikarita cannot copy the commit exactly (for example a
commit signed with a key that is not your default key), it replaces
nothing and says so; CI then finds the old map.

To undo a merge or a pick that ikarita replaced, reset to `ORIG_HEAD`
(after a merge) or, right after it, to `HEAD@{2}`. `HEAD@{1}` is the
replaced commit, not the commit before. The entry of `git reflog` names
the commit to reset to.

### Remove the hooks (alpha.2)

ikarita has no command for this. In each clone:

1. Delete the four scripts that ikarita wrote: `.git/hooks/pre-commit`,
   `pre-merge-commit`, `post-commit` and `post-merge`, each only when its
   second line starts with `# Written by ikarita`.
2. Move each `.git/hooks/before-ikarita/<event>` back to
   `.git/hooks/<event>`.
3. Remove the merge driver:
   `git config --local --remove-section merge.ikarita`.

The next `ikarita map`, `check` or `open` installs the hooks and the
merge driver again while the repository has `docs/ikarita/`. No option
of ikarita stops this. To stop using ikarita in a repository, also
remove `docs/ikarita/` and `.github/workflows/ikarita.yml` in a commit.

## Known limits

This alpha has these known limits:

- The Rust and Go readers parse in a child process. On macOS this child
  has no memory limit, because macOS does not enforce one: a hostile
  file can make it use some hundreds of megabytes. The child gives its
  memory back when it ends.
- The Rust reader keeps at most 10 000 different paths of one file.
  Over this budget, the map does not show all the relations of that file
  and says so. The largest real file that we measured has about 3 000.
- The Rust reader does not read a file with one very large function:
  about 20 000 match arms or items inside the function, or about 6 666
  `else if` branches. The function does not need to be deeply nested.
  The map says that it did not read the file, and maps the other files.
  People do not write such code, but generated code can reach it.

Each limit has an issue in
[docs/issues](https://github.com/ikarita-dev/ikarita/tree/main/docs/issues).

The hooks (alpha.2) do not update the map at a rebase, at a cherry-pick
or a revert of several commits, at `git commit --no-verify`, or at a
merge on GitHub. The CI job then fails; run `ikarita map` and commit.

A build from source (a clone, `cargo install --path` or `--git`) is not
a release: crates.io can lack its version. So it writes no CI job file
and never raises the version of a map, and a new map gets its version
with `+source` (for example `0.1.0-alpha.2+source`). The first release
build from crates.io that runs on that map gives it its own version and
writes the CI job file. A map that a build from source made with a newer
version than this alpha still needs that build until the version is
published, because this alpha does not write over it.

## The spec

The design record and the spec of ikarita v0 are in the repository:
[docs/spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec).

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The map that ikarita makes of your repository belongs to you. The licence of
ikarita does not apply to it.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
