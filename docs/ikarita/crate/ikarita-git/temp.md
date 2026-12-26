---
type: Part
title: "module ikarita-git::temp"
description: "The temporary folders of the tool (13a, \"The export\", \"The cleanup\"): `<name>-<16 random hexadecimal digits>` with mode 700 in the temporary folder of the system, never inside the repository."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::temp`

# module `ikarita-git::temp`

- Kind: module
- Code: [`crates/git/src/temp.rs`](../../../../crates/git/src/temp.rs)

## What it does

> The temporary folders of the tool (13a, "The export", "The cleanup"):
> `<name>-<16 random hexadecimal digits>` with mode 700 in the temporary
> folder of the system, never inside the repository. Each folder is
> deleted with all its files when its value is dropped, and on a signal
> (`remove_temporary_folders`).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-git::blob`](blob.md) · approximate · `use` line · [`crates/git/src/blob.rs:8`](../../../../crates/git/src/blob.rs#L8)
- [module `ikarita-git::export`](export.md) · approximate · `use` line · [`crates/git/src/export.rs:14`](../../../../crates/git/src/export.rs#L14)
- [module `ikarita-git::index`](~69ndex.md) · approximate · `use` line · [`crates/git/src/index.rs:11`](../../../../crates/git/src/index.rs#L11)
- [module `ikarita-git::replace`](replace.md) · approximate · `use` line · [`crates/git/src/replace.rs:21`](../../../../crates/git/src/replace.rs#L21)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/unwritten.rs:10`](../../../../crates/git/src/unwritten.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__blob["module blob"]
  crate__ikarita_git__export["module export"]
  crate__ikarita_git___T69ndex["module index"]
  crate__ikarita_git__replace["module replace"]
  crate__ikarita_git__temp["module temp"]:::this
  crate__ikarita_git__unwritten["module unwritten"]
  crate__ikarita_git__blob -.-> crate__ikarita_git__temp
  crate__ikarita_git__export -.-> crate__ikarita_git__temp
  crate__ikarita_git___T69ndex -.-> crate__ikarita_git__temp
  crate__ikarita_git__replace -.-> crate__ikarita_git__temp
  crate__ikarita_git__unwritten -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```
