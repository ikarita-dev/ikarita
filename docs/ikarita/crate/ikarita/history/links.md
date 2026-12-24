---
type: Part
title: "module ikarita::history::links"
description: "The links to the code (12e, \"A place in the code\"): the two checked names of the remote `origin`, the base addresses `now` and `before`, and the files of the map of now that are not committed."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::links`

# module `ikarita::history::links`

- Kind: module
- Code: [`src/history/links.rs`](../../../../../src/history/links.rs)

## What it does

> The links to the code (12e, "A place in the code"): the two checked
> names of the remote `origin`, the base addresses `now` and `before`,
> and the files of the map of now that are not committed. No network.
>
> The tool never copies the address of the remote: it keeps only the
> owner and the name of an address of one of the three forms of GitHub,
> and writes them in the one fixed form of step 3 (14a, "What a snapshot
> must never hold", 5). A failed git call gives null, never an error:
> the links never stop `open` or `share`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line · [`src/history/links.rs:13`](../../../../../src/history/links.rs#L13)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/history/links.rs:14`](../../../../../src/history/links.rs#L14)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line · [`src/history/links.rs:17`](../../../../../src/history/links.rs#L17)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita::leaving`](../leaving.md) · approximate · `use` line · [`src/leaving.rs:14`](../../../../../src/leaving.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__links["module links"]:::this
  crate__ikarita__leaving["module leaving"]:::outside
  crate__ikarita__snapshot["module snapshot"]:::outside
  crate__ikarita__history__links -.-> crate__ikarita_git
  crate__ikarita__history__links -.-> crate__ikarita_model
  crate__ikarita__history__links -.-> crate__ikarita__snapshot
  crate__ikarita__leaving -.-> crate__ikarita__history__links
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
