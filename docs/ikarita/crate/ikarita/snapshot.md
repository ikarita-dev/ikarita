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

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 3 relations of parts inside · [`src/snapshot.rs:16`](../../../../src/snapshot.rs#L16)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/snapshot.rs:19`](../../../../src/snapshot.rs#L19)
- [module `ikarita::change_json`](change_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:21`](../../../../src/snapshot.rs#L21)
- [module `ikarita::folders_json`](folders_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:22`](../../../../src/snapshot.rs#L22)
- [module `ikarita::history`](history.md) · approximate · `use` line, and 1 relation of a part inside · [`src/snapshot.rs:24`](../../../../src/snapshot.rs#L24)
- [module `ikarita::places_json`](places_json.md) · approximate · 2 relations of parts inside · [`src/snapshot/pictures.rs:12`](../../../../src/snapshot/pictures.rs#L12)
- [module `ikarita::reach_json`](reach_json.md) · approximate · `use` line · [`src/snapshot.rs:26`](../../../../src/snapshot.rs#L26)
- [module `ikarita::snapshot_map`](snapshot_map.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:28`](../../../../src/snapshot.rs#L28)
- [module `ikarita::tree_json`](tree_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:29`](../../../../src/snapshot.rs#L29)
- [module `ikarita::unread_json`](unread_json.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:30`](../../../../src/snapshot.rs#L30)

Indirect: 39 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 8 relations of parts inside · [`src/commands/comment.rs:23`](../../../../src/commands/comment.rs#L23)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/links.rs:17`](../../../../src/history/links.rs#L17)
- [module `ikarita::serve`](serve.md) · approximate · 2 relations of parts inside · [`src/serve/describe.rs:23`](../../../../src/serve/describe.rs#L23)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 3 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson["module places_json"]:::outside
  subgraph crate__ikarita__snapshot ["module snapshot"]
    crate__ikarita__snapshot__levels["module levels"]
    crate__ikarita__snapshot__pictures["module pictures"]
    crate__ikarita__snapshot__places_Uof_Unow["module places_of_now"]
    crate__ikarita__snapshot__route["module route"]
  end
  crate__ikarita__snapshot__levels -.-> crate__ikarita_core
  crate__ikarita__snapshot__levels -.-> crate__ikarita_model
  crate__ikarita__snapshot__levels -.-> crate__ikarita__snapshot__pictures
  crate__ikarita__snapshot__levels -.-> crate__ikarita__snapshot__places_Uof_Unow
  crate__ikarita__snapshot__pictures -.-> crate__ikarita_core
  crate__ikarita__snapshot__pictures -.-> crate__ikarita_model
  crate__ikarita__snapshot__pictures -.-> crate__ikarita__places_Ujson
  crate__ikarita__snapshot__pictures -.-> crate__ikarita__snapshot__route
  crate__ikarita__snapshot__places_Uof_Unow -.-> crate__ikarita_core
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::snapshot::levels`](snapshot/levels.md) · Calculates the places of each level and gives them to the page: the picture of now, the one of the view Change and the ones with each helper. · uses 4, used by 0

### Row 2

- [module `ikarita::snapshot::pictures`](snapshot/pictures.md) · Writes the pictures of a level into the page with each value one time, so a large repository still fits. · uses 4, used by 1
- [module `ikarita::snapshot::places_of_now`](snapshot/places_of_now.md) · Gives the views Structure and Impact their places, with no empty room for what only the view Change shows. · uses 1, used by 1
- [module `ikarita::snapshot::route`](snapshot/route.md) · Makes the text of the route of a line short, with steps that start at the point before; the browser draws the same line. · uses 0, used by 1
