---
type: Part
title: "module ikarita::snapshot_map"
description: "The map data in a snapshot (14a, \"The map data in the snapshot\"; D162): the map data of 02c, in its key order, without the keys that the page never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a text of a description, and `pattern` of an entry point and of a page."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::snapshot_map`

# module `ikarita::snapshot_map`

- Kind: module
- Code: [`src/snapshot_map.rs`](../../../../src/snapshot_map.rs)

## What it does

> The map data in a snapshot (14a, "The map data in the snapshot"; D162):
> the map data of 02c, in its key order, without the keys that the page
> never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a
> text of a description, and `pattern` of an entry point and of a page.
> An entry of `notLookedFor` with no place is left out too: the card shows
> only the entries of a place, and the README of the map shows all.
> `now` and the removed parts of the change data have this form.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/snapshot_map.rs:15`](../../../../src/snapshot_map.rs#L15)

## Used by

- [module `ikarita::change_json`](change_json.md) · approximate · `use` line, path in the code · [`src/change_json.rs:13`](../../../../src/change_json.rs#L13)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:22`](../../../../src/serve/describe.rs#L22)
- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:23`](../../../../src/snapshot.rs#L23)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__change_Ujson["module change_json"]
  crate__ikarita__serve["module serve"]
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__snapshot_Umap["module snapshot_map"]:::this
  crate__ikarita__change_Ujson -.-> crate__ikarita__snapshot_Umap
  crate__ikarita__serve -.-> crate__ikarita__snapshot_Umap
  crate__ikarita__snapshot -.-> crate__ikarita__snapshot_Umap
  crate__ikarita__snapshot_Umap -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
