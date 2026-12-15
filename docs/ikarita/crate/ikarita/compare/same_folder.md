---
type: Part
title: "module ikarita::compare::same_folder"
description: "Two paths of the repository that differ only in the letter case, compared by the entry on the disk, not by the bytes: a gitlink of the index against a map folder (09a, the safety rule, step 1), and a file of the tree against a map file (10b, step 5)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::compare`](../compare.md) › module `ikarita::compare::same_folder`

# module `ikarita::compare::same_folder`

- Kind: module
- Code: [`src/compare/same_folder.rs`](../../../../../src/compare/same_folder.rs)

## What it does

> Two paths of the repository that differ only in the letter case,
> compared by the entry on the disk, not by the bytes: a gitlink of the
> index against a map folder (09a, the safety rule, step 1), and a file
> of the tree against a map file (10b, step 5). On a disk that ignores
> the letter case (the default on macOS), the gitlink `Docs` is the
> folder `docs` and `Readme.md` is `README.md`; on a disk that keeps it
> (Linux), they are two entries.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
