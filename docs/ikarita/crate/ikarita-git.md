---
type: Part
title: "crate ikarita-git"
description: "Each call of git, as a typed function."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-git`

# crate `ikarita-git`

- Kind: crate
- Output: library
- Code: [`crates/git/src/lib.rs`](../../../crates/git/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: Each call of git, as a typed function.

The doc comment:

> Each call of git, as a typed function (16a). The tool reads git only
> with the `git` command (10a).
>
> Each call runs as `git -C <folder> …`, with the time limit of 60
> seconds (10a), with the environment that the caller gives, as git gave
> it (11a, "The start of each event"): in a hook, `GIT_DIR`,
> `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the other variables of git stay,
> so that the tool reads the repository and the index of that hook. The
> only change is `LC_ALL=C`, which keeps the messages of git in English,
> so that the tool can read them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](ikarita-exec.md) · exact · Cargo dependency, `use` line, path in the code · [`crates/git/Cargo.toml:11`](../../../crates/git/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 2 relations of parts inside · [`Cargo.toml:55`](../../../Cargo.toml#L55)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_exec("crate ikarita-exec · library")
  crate__ikarita_git("crate ikarita-git · library"):::this
  crate__ikarita --> crate__ikarita_git
  crate__ikarita_git --> crate__ikarita_exec
  classDef this stroke-width:3px
```

## Inside

This level has 3 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_git ["crate ikarita-git · library"]
    crate__ikarita_git__gitlinks["module gitlinks"]
    crate__ikarita_git__ignore["module ignore"]
    crate__ikarita_git__version["module version"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-git::gitlinks`](ikarita-git/gitlinks.md) · The gitlinks of the index (`git ls-files --stage`), for the safety rule of the map folder (09a, step 1): a submodule at a path, also one that is not checked out, whose folder is empty. · uses 0, used by 0
- [module `ikarita-git::ignore`](ikarita-git/ignore.md) · Which paths git ignores (`git check-ignore`), for the warning `map-folder-ignored` (10d). · uses 0, used by 0
- [module `ikarita-git::version`](ikarita-git/version.md) · The version of git (10a): the first three numbers after `git version `, and the oldest version that the tool needs. · uses 0, used by 0
