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

- [module `ikarita-git::blob`](blob.md) · approximate · `use` line · [`crates/git/src/blob.rs:9`](../../../../crates/git/src/blob.rs#L9)
- [module `ikarita-git::export`](export.md) · approximate · `use` line · [`crates/git/src/export.rs:15`](../../../../crates/git/src/export.rs#L15)
- [module `ikarita-git::filtered`](filtered.md) · approximate · `use` line · [`crates/git/src/filtered.rs:19`](../../../../crates/git/src/filtered.rs#L19)
- [module `ikarita-git::index`](~69ndex.md) · approximate · `use` line · [`crates/git/src/index.rs:12`](../../../../crates/git/src/index.rs#L12)
- [module `ikarita-git::reading`](reading.md) · approximate · `use` line · [`crates/git/src/reading.rs:15`](../../../../crates/git/src/reading.rs#L15)
- [module `ikarita-git::replace`](replace.md) · approximate · `use` line · [`crates/git/src/replace.rs:22`](../../../../crates/git/src/replace.rs#L22)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/unwritten.rs:10`](../../../../crates/git/src/unwritten.rs#L10)

Indirect: 6 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
