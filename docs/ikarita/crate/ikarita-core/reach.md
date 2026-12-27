---
type: Part
title: "module ikarita-core::reach"
description: "Finds the routes that reach each file of an app, thus the pages that a person must check after a change, and gives the way of each address the files that send it and join it, with what its reader does not follow."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::reach`

# module `ikarita-core::reach`

- Kind: module
- Code: [`crates/core/src/reach.rs`](../../../../crates/core/src/reach.rs)

## What it does

The description file:

> Finds the routes that reach each file of an app, thus the pages that a person must check after a change, and gives the way of each address the files that send it and join it, with what its reader does not follow.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 67dca00. The code changed after this text.

The doc comment:

> The routes that reach each file, from the steps of the readers (33b, "Release C"): it answers which addresses a person must check after a change of a file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/core/src/reach.rs:6`](../../../../crates/core/src/reach.rs#L6)
- [module `ikarita-core::request`](request.md) · approximate · `use` line · [`crates/core/src/reach.rs:9`](../../../../crates/core/src/reach.rs#L9)
- [module `ikarita-core::run`](run.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/reach.rs:10`](../../../../crates/core/src/reach.rs#L10)

Indirect: 28 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code · [`crates/core/src/build.rs:24`](../../../../crates/core/src/build.rs#L24)
- [module `ikarita-core::differs`](differs.md) · approximate · `use` line, path in the code · [`crates/core/src/differs.rs:15`](../../../../crates/core/src/differs.rs#L15)
- [module `ikarita-core::pages`](pages.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/pages.rs:25`](../../../../crates/core/src/pages.rs#L25)
- [module `ikarita-core::request`](request.md) · approximate · 2 relations of parts inside · [`crates/core/src/request/inside/asks.rs:10`](../../../../crates/core/src/request/inside/asks.rs#L10)
- [module `ikarita-core::touched`](touched.md) · approximate · 2 relations of parts inside · [`crates/core/src/touched/parts.rs:12`](../../../../crates/core/src/touched/parts.rs#L12)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__differs["module differs"]
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__reach["module reach"]:::this
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__touched["module touched"]
  crate__ikarita_core__build -.-> crate__ikarita_core__reach
  crate__ikarita_core__differs -.-> crate__ikarita_core__reach
  crate__ikarita_core__pages -.-> crate__ikarita_core__reach
  crate__ikarita_core__reach -.-> crate__ikarita_model
  crate__ikarita_core__reach -.-> crate__ikarita_core__request
  crate__ikarita_core__reach -.-> crate__ikarita_core__run
  crate__ikarita_core__request -.-> crate__ikarita_core__reach
  crate__ikarita_core__touched -.-> crate__ikarita_core__reach
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__run["module run"]:::outside
  subgraph crate__ikarita_core__reach ["module reach"]
    crate__ikarita_core__reach__asks["module asks"]
    crate__ikarita_core__reach__onward["module onward"]
    crate__ikarita_core__reach__ways["module ways"]
  end
  crate__ikarita_core__reach__asks -.-> crate__ikarita_model
  crate__ikarita_core__reach__asks -.-> crate__ikarita_core__run
  crate__ikarita_core__reach__onward -.-> crate__ikarita_model
  crate__ikarita_core__reach__ways -.-> crate__ikarita_model
  crate__ikarita_core__reach__ways -.-> crate__ikarita_core__reach__asks
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::reach::onward`](reach/onward.md) · What the code of a file asks, also through the files after it (33i): the sure steps of the readers, with the tables and the services of each function. · uses 1, used by 0
- [module `ikarita-core::reach::ways`](reach/ways.md) · The way of each address (35a): the line of the routes, the function that answers, and the tables and the services that the code of this address can use, each with its place. · uses 2, used by 0

### Row 2

- [module `ikarita-core::reach::asks`](reach/asks.md) · The code with its own way that an address asks (35c): another address, a server action, or a function that a library runs. · uses 2, used by 1
