---
type: Part
title: "module ikarita-reader-go::request::outline"
description: "The outline of one Go file for the path of a request (33e, \"How the reader works\"): its functions with their calls, the fields of its types, its package variables and its texts."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::outline`

# module `ikarita-reader-go::request::outline`

- Kind: module
- Code: [`crates/reader-go/src/request/outline.rs`](../../../../../crates/reader-go/src/request/outline.rs)

## What it does

> The outline of one Go file for the path of a request (33e, "How the
> reader works"): its functions with their calls, the fields of its
> types, its package variables and its texts. The parse child makes it
> from the syntax tree, so the reader keeps no tree. Its JSON has short
> keys and no empty field: the reader reads one outline for each file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/outline/expr.rs:38`](../../../../../crates/reader-go/src/request/outline/expr.rs#L38)
- [module `ikarita-reader-go::patterns`](../patterns.md) · approximate · 6 relations of parts inside · [`crates/reader-go/src/request/outline/body.rs:11`](../../../../../crates/reader-go/src/request/outline/body.rs#L11)

## Used by

- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:12`](../../../../../crates/reader-go/src/parse.rs#L12)
- [module `ikarita-reader-go::request::folder_texts`](folder_texts.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/folder_texts.rs:8`](../../../../../crates/reader-go/src/request/folder_texts.rs#L8)
- [module `ikarita-reader-go::request::gorm`](gorm.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:9`](../../../../../crates/reader-go/src/request/gorm.rs#L9)
- [module `ikarita-reader-go::request::handlers`](handlers.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/handlers.rs:6`](../../../../../crates/reader-go/src/request/handlers.rs#L6)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/index.rs:7`](../../../../../crates/reader-go/src/request/index.rs#L7)
- [module `ikarita-reader-go::request::reach`](reach.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:12`](../../../../../crates/reader-go/src/request/reach.rs#L12)
- [module `ikarita-reader-go::request::routers`](routers.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-go/src/request/routers.rs:12`](../../../../../crates/reader-go/src/request/routers.rs#L12)
- [module `ikarita-reader-go::request::templates`](templates.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:10`](../../../../../crates/reader-go/src/request/templates.rs#L10)
- [module `ikarita-reader-go::request::texts`](texts.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/texts.rs:10`](../../../../../crates/reader-go/src/request/texts.rs#L10)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/values.rs:10`](../../../../../crates/reader-go/src/request/values.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 2 related parts outside and 16 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  subgraph crate__ikarita_reader_go__request__outline ["module outline"]
    crate__ikarita_reader_go__request__outline__body["module body"]
    crate__ikarita_reader_go__request__outline__calls["module calls"]
    crate__ikarita_reader_go__request__outline__declared["module declared"]
    crate__ikarita_reader_go__request__outline__expr["module expr"]
    crate__ikarita_reader_go__request__outline__file["module file"]
    crate__ikarita_reader_go__request__outline__types["module types"]
  end
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__expr
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__calls -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__calls -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__declared -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__declared -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__declared
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__types -.-> crate__ikarita_reader_go__patterns
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::outline::calls`](outline/calls.md) · The calls of a function body. · uses 2, used by 0
- [module `ikarita-reader-go::request::outline::file`](outline/file.md) · The outline of a file: its declarations, one after the other. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-go::request::outline::body`](outline/body.md) · The steps of a function body: its variables, its statements and its expressions. · uses 3, used by 3

### Row 3

- [module `ikarita-reader-go::request::outline::declared`](outline/declared.md) · The types that a file declares. · uses 2, used by 1
- [module `ikarita-reader-go::request::outline::expr`](outline/expr.md) · The expressions of a function body. · uses 4, used by 1
- [module `ikarita-reader-go::request::outline::types`](outline/types.md) · The types as the code writes them, and the lists of parameters. · uses 1, used by 4
