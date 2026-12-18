---
type: Part
title: "module ikarita-core::pages::words"
description: "The words of a page (09b, \"The words of a page\"), the name and the title of a part, and its summary (09a, \"The description in the header\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::words`

# module `ikarita-core::pages::words`

- Kind: module
- Code: [`crates/core/src/pages/words.rs`](../../../../../crates/core/src/pages/words.rs)

## What it does

> The words of a page (09b, "The words of a page"), the name and the
> title of a part, and its summary (09a, "The description in the
> header").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/words.rs:5`](../../../../../crates/core/src/pages/words.rs#L5)
- [module `ikarita-core::addresses`](../addresses.md) · approximate · path in the code · [`crates/core/src/pages/words.rs:166`](../../../../../crates/core/src/pages/words.rs#L166)
- [module `ikarita-core::pages::text`](text.md) · approximate · `use` line · [`crates/core/src/pages/words.rs:7`](../../../../../crates/core/src/pages/words.rs#L7)
- [module `ikarita-core::services`](../services.md) · approximate · path in the code · [`crates/core/src/pages/words.rs:166`](../../../../../crates/core/src/pages/words.rs#L166)

## Used by

- [module `ikarita-core::pages::levels`](levels.md) · approximate · `use` line · [`crates/core/src/pages/levels.rs:12`](../../../../../crates/core/src/pages/levels.rs#L12)
- [module `ikarita-core::pages::mermaid`](mermaid.md) · approximate · `use` line · [`crates/core/src/pages/mermaid.rs:9`](../../../../../crates/core/src/pages/mermaid.rs#L9)
- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:15`](../../../../../crates/core/src/pages/part_page.rs#L15)
- [module `ikarita-core::pages::relations`](relations.md) · approximate · `use` line · [`crates/core/src/pages/relations.rs:10`](../../../../../crates/core/src/pages/relations.rs#L10)
- [module `ikarita-core::pages::used_for`](used_for.md) · approximate · `use` line · [`crates/core/src/pages/used_for.rs:12`](../../../../../crates/core/src/pages/used_for.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__addresses["module addresses"]:::outside
  crate__ikarita_core__pages__levels["module levels"]
  crate__ikarita_core__pages__mermaid["module mermaid"]
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__relations["module relations"]
  crate__ikarita_core__pages__text["module text"]
  crate__ikarita_core__pages__used_Ufor["module used_for"]
  crate__ikarita_core__pages__words["module words"]:::this
  crate__ikarita_core__services["module services"]:::outside
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__mermaid -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__relations -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__used_Ufor -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__words -.-> crate__ikarita_model
  crate__ikarita_core__pages__words -.-> crate__ikarita_core__addresses
  crate__ikarita_core__pages__words -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__words -.-> crate__ikarita_core__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
