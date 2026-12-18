---
type: Part
title: "module ikarita-core::pages::text"
description: "Text from the code in a page (09a, \"A YAML string\"; 09c, \"Links\", \"Text from the code\"): the code span, the YAML string, the summary on one line, the targets of the links and the quote of a doc comment."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::text`

# module `ikarita-core::pages::text`

- Kind: module
- Code: [`crates/core/src/pages/text.rs`](../../../../../crates/core/src/pages/text.rs)

## What it does

> Text from the code in a page (09a, "A YAML string"; 09c, "Links",
> "Text from the code"): the code span, the YAML string, the summary on
> one line, the targets of the links and the quote of a doc comment.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/pages/text.rs:7`](../../../../../crates/core/src/pages/text.rs#L7)

## Used by

- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:12`](../../../../../crates/core/src/pages/part_page.rs#L12)
- [module `ikarita-core::pages::readme`](readme.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:8`](../../../../../crates/core/src/pages/readme.rs#L8)
- [module `ikarita-core::pages::relations`](relations.md) · approximate · `use` line · [`crates/core/src/pages/relations.rs:9`](../../../../../crates/core/src/pages/relations.rs#L9)
- [module `ikarita-core::pages::used_for`](used_for.md) · approximate · `use` line · [`crates/core/src/pages/used_for.rs:11`](../../../../../crates/core/src/pages/used_for.rs#L11)
- [module `ikarita-core::pages::words`](words.md) · approximate · `use` line · [`crates/core/src/pages/words.rs:7`](../../../../../crates/core/src/pages/words.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__readme["module readme"]
  crate__ikarita_core__pages__relations["module relations"]
  crate__ikarita_core__pages__text["module text"]:::this
  crate__ikarita_core__pages__used_Ufor["module used_for"]
  crate__ikarita_core__pages__words["module words"]
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__relations -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__text -.-> crate__ikarita_model
  crate__ikarita_core__pages__used_Ufor -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__words -.-> crate__ikarita_core__pages__text
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
