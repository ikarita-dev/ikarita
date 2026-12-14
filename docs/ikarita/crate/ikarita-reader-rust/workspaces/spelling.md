---
type: Part
title: "module ikarita-reader-rust::workspaces::spelling"
description: "The spelling of a path from `cargo` (04a, step 5.2): `cargo` can name a manifest in another way than the file list (cargo 1.99 drops the byte 0x7F of a folder name; on macOS, git and cargo can spell a decomposed `é` in two ways)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::spelling`

# module `ikarita-reader-rust::workspaces::spelling`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/spelling.rs`](../../../../../crates/reader-rust/src/workspaces/spelling.rs)

## What it does

> The spelling of a path from `cargo` (04a, step 5.2): `cargo` can name a
> manifest in another way than the file list (cargo 1.99 drops the byte
> 0x7F of a folder name; on macOS, git and cargo can spell a decomposed
> `é` in two ways). The answer of `cargo` for a candidate must hold that
> candidate, else the reader gives an entry at the candidate.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
