---
type: Part
title: "module ikarita-core::pages"
description: "The committed map (09a–09e, D71, D101, D110, D113): the bytes of each file of the folder `docs/<name>/`, made in memory from the map data."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::pages`

# module `ikarita-core::pages`

- Kind: module
- Code: [`crates/core/src/pages.rs`](../../../../crates/core/src/pages.rs)

## What it does

> The committed map (09a–09e, D71, D101, D110, D113): the bytes of each
> file of the folder `docs/<name>/`, made in memory from the map data.
> The core writes no file: it gives each file as a path and bytes.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 9 relations of parts inside · [`crates/core/src/pages.rs:17`](../../../../crates/core/src/pages.rs#L17)
- [module `ikarita-core::hash`](hash.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/names.rs:10`](../../../../crates/core/src/pages/names.rs#L10)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/pages.rs:19`](../../../../crates/core/src/pages.rs#L19)
- [module `ikarita-core::neighbours`](neighbours.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/pages.rs:20`](../../../../crates/core/src/pages.rs#L20)
- [module `ikarita-core::places`](places.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/levels.rs:15`](../../../../crates/core/src/pages/levels.rs#L15)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__hash["module hash"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__neighbours["module neighbours"]
  crate__ikarita_core__pages["module pages"]:::this
  crate__ikarita_core__places["module places"]
  crate__ikarita_core__pages -.-> crate__ikarita_model
  crate__ikarita_core__pages -.-> crate__ikarita_core__hash
  crate__ikarita_core__pages -.-> crate__ikarita_core__levels
  crate__ikarita_core__pages -.-> crate__ikarita_core__neighbours
  crate__ikarita_core__pages -.-> crate__ikarita_core__places
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 9 parts inside, 5 related parts outside and 31 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::pages::index`](pages/~69ndex.md) · The index of one level for its pages: each line by its pair, the lines of each box, and the outside boxes. · uses 2, used by 0
- [module `ikarita-core::pages::names`](pages/names.md) · The path of the page of each part (09a, "The file of each part", D150): the encoding `E` of a name, the encoding `F` of a folder, the path of each role, and the two rules of each segment. · uses 2, used by 0
- [module `ikarita-core::pages::part_page`](pages/part_page.md) · The page of a part (09c, "The page of a part", D110, D113): the header, the path, the heading and the facts, what it does, the entry points and pages, Uses, Used by, Neighbours and Inside. · uses 6, used by 0

### Row 2

- [module `ikarita-core::pages::readme`](pages/readme.md) · The README page of the committed map (09c, "The README page", D101): level 1, what the map did not look for, and the parts with no description. · uses 3, used by 2
- [module `ikarita-core::pages::relations`](pages/relations.md) · The sections of a page of a part that come from its relations and its items (09c): "Entry points and pages", "Uses", "Used by" and "Neighbours". · uses 7, used by 1

### Row 3

- [module `ikarita-core::pages::levels`](pages/levels.md) · The picture of a level, its limit, and the list of its parts by row (09b, "The limit of a picture", "The list of the parts by row"): level 1 in the README, and the inside of a part. · uses 5, used by 2
- [module `ikarita-core::pages::mermaid`](pages/mermaid.md) · The Mermaid pictures of the committed map (09b, "The pictures"): the identifier and the box of a part, the line of a relation, the order of the lines of a picture, and the limit of a picture (D114, D123). · uses 3, used by 2

### Row 4

- [module `ikarita-core::pages::text`](pages/text.md) · Text from the code in a page (09a, "A YAML string"; 09c, "Links", "Text from the code"): the code span, the YAML string, the summary on one line, the targets of the links and the quote of a doc comment. · uses 1, used by 4
- [module `ikarita-core::pages::words`](pages/words.md) · The words of a page (09b, "The words of a page"), the name and the title of a part, and its summary (09a, "The description in the header"). · uses 2, used by 4
