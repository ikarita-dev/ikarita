---
type: Part
title: "module ikarita-reader-js::framework"
description: "The pages and the routes of frameworks (22c, \"The pages and routes of frameworks\"): Next.js (the app router and the pages router), Astro, SvelteKit and Nuxt (25b, D384) list their pages and route handlers by the names of their files, with the route path as label (D312, D313)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::framework`

# module `ikarita-reader-js::framework`

- Kind: module
- Code: [`crates/reader-js/src/framework.rs`](../../../../crates/reader-js/src/framework.rs)

## What it does

> The pages and the routes of frameworks (22c, "The pages and routes of
> frameworks"): Next.js (the app router and the pages router), Astro,
> SvelteKit and Nuxt (25b, D384) list their pages and route handlers by
> the names of their files, with the route path as label (D312, D313).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/framework.rs:8`](../../../../crates/reader-js/src/framework.rs#L8)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/framework.rs:10`](../../../../crates/reader-js/src/framework.rs#L10)
- [module `ikarita-reader-js::entries`](entries.md) · approximate · `use` line · [`crates/reader-js/src/framework.rs:11`](../../../../crates/reader-js/src/framework.rs#L11)
- [module `ikarita-reader-js::leave`](leave.md) · approximate · path in the code · [`crates/reader-js/src/framework.rs:123`](../../../../crates/reader-js/src/framework.rs#L123)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/framework.rs:12`](../../../../crates/reader-js/src/framework.rs#L12)

Indirect: 38 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parts`](parts.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:191`](../../../../crates/reader-js/src/parts.rs#L191)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__entries["module entries"]
  crate__ikarita_reader_js__framework["module framework"]:::this
  crate__ikarita_reader_js__leave["module leave"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__framework -.-> crate__ikarita_model
  crate__ikarita_reader_js__framework -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__framework -.-> crate__ikarita_reader_js__entries
  crate__ikarita_reader_js__framework -.-> crate__ikarita_reader_js__leave
  crate__ikarita_reader_js__framework -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__framework
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_js__framework ["module framework"]
    crate__ikarita_reader_js__framework__path["module path"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::framework::path`](framework/path.md) · The route path of a file of a framework (22c, "The route path"). · uses 0, used by 0
