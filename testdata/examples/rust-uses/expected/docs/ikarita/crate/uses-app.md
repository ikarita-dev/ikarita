---
type: Part
title: "crate uses-app"
description: "The app of the example."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `uses-app`

# crate `uses-app`

- Kind: crate
- Output: library, binary
- Code: [`crates/uses-app/src/lib.rs`](../../../crates/uses-app/src/lib.rs)

## What it does

> The app of the example.

## Entry points and pages

None.

## Uses

- [crate `uses-core`](uses-core.md) · exact · Cargo dependency, and 6 relations of parts inside · [`crates/uses-app/Cargo.toml:7`](../../../crates/uses-app/Cargo.toml#L7)
- [crate `uses-store`](uses-store.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/uses-app/Cargo.toml:9`](../../../crates/uses-app/Cargo.toml#L9)
- [crate `uses_util`](uses_util.md) · exact · Cargo dependency, and 3 relations of parts inside · [`crates/uses-app/Cargo.toml:8`](../../../crates/uses-app/Cargo.toml#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::this
  crate__uses_core("crate uses-core · library")
  crate__uses_store("crate uses-store · library")
  crate__uses_Uutil("crate uses_util · library")
  crate__uses_app --> crate__uses_core
  crate__uses_app --> crate__uses_store
  crate__uses_app --> crate__uses_Uutil
  classDef this stroke-width:3px
```

## Inside

This part has 5 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library"):::outside
  crate__uses_store("crate uses-store · library"):::outside
  crate__uses_Uutil("crate uses_util · library"):::outside
  subgraph crate__uses_app ["crate uses-app · library, binary"]
    crate__uses_app__binary_uses_app["binary uses-app"]
    crate__uses_app__api["module api"]
    crate__uses_app__cli["module cli"]
    crate__uses_app__jobs["module jobs"]
    crate__uses_app__model["module model"]
  end
  crate__uses_app__binary_uses_app -.-> crate__uses_app__cli
  crate__uses_app__api -.-> crate__uses_core
  crate__uses_app__api -.-> crate__uses_store
  crate__uses_app__api -.-> crate__uses_Uutil
  crate__uses_app__api -.-> crate__uses_app__jobs
  crate__uses_app__api -.-> crate__uses_app__model
  crate__uses_app__cli -.-> crate__uses_app__model
  crate__uses_app__jobs -.-> crate__uses_core
  crate__uses_app__jobs -.-> crate__uses_Uutil
  crate__uses_app__jobs -.-> crate__uses_app__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `crates/uses-app/src/main.rs`](uses-app/binary-uses-app.md) · The command of the app. · uses 1, used by 0
- [module `uses-app::api`](uses-app/api.md) · The API of the app. · uses 5, used by 0

### Row 2

- [module `uses-app::cli`](uses-app/cli.md) · The command line, which names the library of its own crate. · uses 1, used by 1
- [module `uses-app::jobs`](uses-app/jobs.md) · The jobs of the app. · uses 3, used by 1
- [module `uses-app::model`](uses-app/model.md) · The model of the app. · uses 0, used by 3
