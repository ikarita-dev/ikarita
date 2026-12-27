---
type: Part
title: "module ikarita::snapshot"
description: "The snapshot (14a, \"The snapshot\"): the one JSON document that the interactive page draws."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::snapshot`

# module `ikarita::snapshot`

- Kind: module
- Code: [`src/snapshot.rs`](../../../../src/snapshot.rs)

## What it does

> The snapshot (14a, "The snapshot"): the one JSON document that the
> interactive page draws. `open` makes it and puts it into the page;
> `share` makes it with the same code and locks it (D84, D89).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 1 relation of a part inside · [`src/snapshot.rs:13`](../../../../src/snapshot.rs#L13)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/snapshot.rs:16`](../../../../src/snapshot.rs#L16)
- [module `ikarita::change_json`](change_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:18`](../../../../src/snapshot.rs#L18)
- [module `ikarita::folders_json`](folders_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:19`](../../../../src/snapshot.rs#L19)
- [module `ikarita::history`](history.md) · approximate · `use` line, and 1 relation of a part inside · [`src/snapshot.rs:21`](../../../../src/snapshot.rs#L21)
- [module `ikarita::levels_json`](levels_json.md) · approximate · 1 relation of a part inside · [`src/snapshot/levels.rs:11`](../../../../src/snapshot/levels.rs#L11)
- [module `ikarita::places_json`](places_json.md) · approximate · 1 relation of a part inside · [`src/snapshot/levels.rs:12`](../../../../src/snapshot/levels.rs#L12)
- [module `ikarita::reach_json`](reach_json.md) · approximate · `use` line · [`src/snapshot.rs:23`](../../../../src/snapshot.rs#L23)
- [module `ikarita::snapshot_map`](snapshot_map.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:25`](../../../../src/snapshot.rs#L25)
- [module `ikarita::tree_json`](tree_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:26`](../../../../src/snapshot.rs#L26)
- [module `ikarita::unread_json`](unread_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:27`](../../../../src/snapshot.rs#L27)

Indirect: 38 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 8 relations of parts inside · [`src/commands/comment.rs:23`](../../../../src/commands/comment.rs#L23)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/links.rs:17`](../../../../src/history/links.rs#L17)
- [module `ikarita::serve`](serve.md) · approximate · 2 relations of parts inside · [`src/serve/describe.rs:23`](../../../../src/serve/describe.rs#L23)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__levels_Ujson["module levels_json"]:::outside
  crate__ikarita__places_Ujson["module places_json"]:::outside
  subgraph crate__ikarita__snapshot ["module snapshot"]
    crate__ikarita__snapshot__levels["module levels"]
  end
  crate__ikarita__snapshot__levels -.-> crate__ikarita_core
  crate__ikarita__snapshot__levels -.-> crate__ikarita_model
  crate__ikarita__snapshot__levels -.-> crate__ikarita__levels_Ujson
  crate__ikarita__snapshot__levels -.-> crate__ikarita__places_Ujson
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::snapshot::levels`](snapshot/levels.md) · Puts the pictures of the map with their places into the data of the page, with the second picture that only the view Change draws. · uses 4, used by 0
