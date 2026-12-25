---
type: Part
title: "module ikarita-reader-js::component"
description: "The block scanner of the component files (25a, \"The blocks\"; D376): the script blocks of a `.vue`, `.svelte` or `.astro` file, with the rules of their compilers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::component`

# module `ikarita-reader-js::component`

- Kind: module
- Code: [`crates/reader-js/src/component.rs`](../../../../crates/reader-js/src/component.rs)

## What it does

> The block scanner of the component files (25a, "The blocks"; D376):
> the script blocks of a `.vue`, `.svelte` or `.astro` file, with the
> rules of their compilers. A script block is raw text up to its first
> `</script`, as in HTML. The scanner reads the file one time, from its
> start; it parses no markup beyond the tags that it needs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::doc`](doc.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/component/mask.rs:7`](../../../../crates/reader-js/src/component/mask.rs#L7)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/component/mask.rs:8`](../../../../crates/reader-js/src/component/mask.rs#L8)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · path in the code · [`crates/reader-js/src/component.rs:28`](../../../../crates/reader-js/src/component.rs#L28)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/child.rs:14`](../../../../crates/reader-js/src/child.rs#L14)
- [module `ikarita-reader-js::comments`](comments.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/comments.rs:6`](../../../../crates/reader-js/src/comments.rs#L6)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__comments["module comments"]
  crate__ikarita_reader_js__component["module component"]:::this
  crate__ikarita_reader_js__doc["module doc"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__component
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__component
  crate__ikarita_reader_js__component -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__component -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__component -.-> crate__ikarita_reader_js__paths
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]:::outside
  crate__ikarita_reader_js__comments["module comments"]:::outside
  crate__ikarita_reader_js__doc["module doc"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_js__component ["module component"]
    crate__ikarita_reader_js__component__mask["module mask"]
    crate__ikarita_reader_js__component__tag["module tag"]
  end
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__component__mask
  crate__ikarita_reader_js__comments -.-> crate__ikarita_reader_js__component__mask
  crate__ikarita_reader_js__component__mask -.-> crate__ikarita_reader_js__doc
  crate__ikarita_reader_js__component__mask -.-> crate__ikarita_reader_js__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::component::mask`](component/mask.md) · The text that the parser reads for a component file (25a, "The lines", "The language of a block"; D377, D378): the bytes of the file, where each byte outside the script blocks that are read is a space and each line break stays. · uses 2, used by 2
- [module `ikarita-reader-js::component::tag`](component/tag.md) · A start tag of a component file (25a, "The blocks"): its name, its attributes and the byte after its `>`. · uses 0, used by 0
