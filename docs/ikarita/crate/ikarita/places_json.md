---
type: Part
title: "module ikarita::places_json"
description: "The JSON form of the places (08a, \"The output\"; 08b, \"The text form\"): the names of the keys of 08a, in the form of the map data (02c), and each number in the text form of 08b."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::places_json`

# module `ikarita::places_json`

- Kind: module
- Code: [`src/places_json.rs`](../../../../src/places_json.rs)

## What it does

> The JSON form of the places (08a, "The output"; 08b, "The text form"):
> the names of the keys of 08a, in the form of the map data (02c), and
> each number in the text form of 08b. The tests compare it with
> `expected/places.json` (03b); a snapshot holds it without the keys that
> the page never reads (14a, D162).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 4 relations of parts inside · [`src/places_json.rs:14`](../../../../src/places_json.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 2 relations of parts inside · [`src/places_json.rs:15`](../../../../src/places_json.rs#L15)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · 1 relation of a part inside · [`src/snapshot/levels.rs:10`](../../../../src/snapshot/levels.rs#L10)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson["module places_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__places_Ujson -.-> crate__ikarita_core
  crate__ikarita__places_Ujson -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__places_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita__places_Ujson ["module places_json"]
    crate__ikarita__places_Ujson__frame["module frame"]
    crate__ikarita__places_Ujson__now["module now"]
    crate__ikarita__places_Ujson__number["module number"]
    crate__ikarita__places_Ujson__request["module request"]
  end
  crate__ikarita__places_Ujson__frame -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__now -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__now -.-> crate__ikarita_model
  crate__ikarita__places_Ujson__number -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__request -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__request -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::places_json::frame`](places_json/frame.md) · The frame of a level and its head in the JSON form of the places. · uses 1, used by 0
- [module `ikarita::places_json::now`](places_json/now.md) · The places of now of a level in a snapshot (14a, "The levels"; 08a, "The places of now"; D271), in a short form: the page takes each value that it does not hold from the places of the change view. · uses 2, used by 0
- [module `ikarita::places_json::number`](places_json/number.md) · The text form of a number of the places (08b). · uses 1, used by 0
- [module `ikarita::places_json::request`](places_json/request.md) · The keys of the picture of a request (33a, 33b) in the JSON form of the places. · uses 2, used by 0
