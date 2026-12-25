---
type: Part
title: "module ikarita-reader-js::handlers"
description: "The handlers of a JavaScript Worker (21c, \"The handlers of a JavaScript Worker\"; D282): each method or property `fetch`, `scheduled`, `queue` or `email` of the `export default` of a file, an object literal or a class."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::handlers`

# module `ikarita-reader-js::handlers`

- Kind: module
- Code: [`crates/reader-js/src/handlers.rs`](../../../../crates/reader-js/src/handlers.rs)

## What it does

> The handlers of a JavaScript Worker (21c, "The handlers of a
> JavaScript Worker"; D282): each method or property `fetch`,
> `scheduled`, `queue` or `email` of the `export default` of a file, an
> object literal or a class. The reader keeps them only for the `main` of
> a Wrangler file (the pattern `js-worker-handler`).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/handlers.rs:10`](../../../../crates/reader-js/src/handlers.rs#L10)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:12`](../../../../crates/reader-js/src/parse.rs#L12)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__handlers["module handlers"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__handlers -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__handlers
  classDef this stroke-width:3px
```
