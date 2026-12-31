---
type: Part
title: "module ikarita-reader-go::request"
description: "The path of a request in a Go app (33e): the routes of the Go libraries with their joined prefixes, and the steps from each handler to the functions, the templates, the scripts and the tables that it can reach."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::request`

# module `ikarita-reader-go::request`

- Kind: module
- Code: [`crates/reader-go/src/request.rs`](../../../../crates/reader-go/src/request.rs)

## What it does

> The path of a request in a Go app (33e): the routes of the Go libraries
> with their joined prefixes, and the steps from each handler to the
> functions, the templates, the scripts and the tables that it can reach.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 14 relations of parts inside · [`crates/reader-go/src/request.rs:9`](../../../../crates/reader-go/src/request.rs#L9)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-go/src/request.rs:29`](../../../../crates/reader-go/src/request.rs#L29)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · 8 relations of parts inside · [`crates/reader-go/src/request/index.rs:9`](../../../../crates/reader-go/src/request/index.rs#L9)
- [module `ikarita-reader-go::tags`](tags.md) · approximate · path in the code · [`crates/reader-go/src/request.rs:272`](../../../../crates/reader-go/src/request.rs#L272)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-go/src/entries.rs:69`](../../../../crates/reader-go/src/entries.rs#L69)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:14`](../../../../crates/reader-go/src/folders/resolve.rs#L14)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/parse.rs:12`](../../../../crates/reader-go/src/parse.rs#L12)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__folders["module folders"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__request["module request"]:::this
  crate__ikarita_reader_go__tags["module tags"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__request
  crate__ikarita_reader_go__folders -.-> crate__ikarita_reader_go__request
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__request
  crate__ikarita_reader_go__request -.-> crate__ikarita_model
  crate__ikarita_reader_go__request -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__request -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request -.-> crate__ikarita_reader_go__tags
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 12 parts inside, 5 related parts outside and 49 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::folder_texts`](request/folder_texts.md) · The texts of the served folders that one file alone does not say (33e, D869): the constants of the other files and packages come from the outlines. · uses 4, used by 0
- [module `ikarita-reader-go::request::helpers`](request/helpers.md) · The packages that only help the tests (33e): Go does not say so in the name of a file, as it does for `_test.go`. · uses 1, used by 0
- [module `ikarita-reader-go::request::reach`](request/reach.md) · What a request can reach from its handler (33e): the functions, and the tables and the templates of each one. · uses 6, used by 0
- [module `ikarita-reader-go::request::routers`](request/routers.md) · The routers of the Go code and their routes (33e, "The routes"): which router holds which other one, with the prefix, through functions, fields and variables. · uses 7, used by 0

### Row 2

- [module `ikarita-reader-go::request::gorm`](request/gorm.md) · The tables of GORM (33e, "The tables"): the model of a call, and the name of its table. · uses 6, used by 1
- [module `ikarita-reader-go::request::templates`](request/templates.md) · The templates of the Go code (33e, "The pages"): the ones of `html/template`, by the name that the code gives, and the ones of templ. · uses 6, used by 1
- [module `ikarita-reader-go::request::texts`](request/texts.md) · The fixed texts of the code: a string, a constant, a sum, `Sprintf` and `path.Join`, with a hole for each part that only the running program knows. · uses 4, used by 4

### Row 3

- [module `ikarita-reader-go::request::handlers`](request/handlers.md) · The function that answers a route (33e, "The routes"): through the functions around it, a function that makes it, and a type with `ServeHTTP`. · uses 3, used by 3
- [module `ikarita-reader-go::request::values`](request/values.md) · What each step of a function is, by the types that the code writes (33e, "How the reader works"). · uses 4, used by 7

### Row 4

- [module `ikarita-reader-go::request::index`](request/~69ndex.md) · The functions, the types and the variables of the Go packages of the repository, and how a name finds them (33e, "How the reader works"). · uses 3, used by 7
- [module `ikarita-reader-go::request::outline`](request/outline.md) · The outline of one Go file for the path of a request (33e, "How the reader works"): its functions with their calls, the fields of its types, its package variables and its texts. · uses 2, used by 10
- [module `ikarita-reader-go::request::words`](request/words.md) · The names of the Go libraries that the path of a request knows (33e, "What the first release reads"). · uses 1, used by 4
