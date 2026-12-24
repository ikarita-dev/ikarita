---
type: Part
title: "crate api"
description: "Answers the questions of the garden."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api`

# crate `api`

- Kind: crate
- Output: binary
- Code: [`crates/api/src/main.rs`](../../../crates/api/src/main.rs)
- Tags: `axum`

## What it does

The description file:

> Answers the questions of the garden.

Written by test/old on 2026-12-24, for commit 1fd0b72.

The doc comment:

> The server of the garden.

## Entry points and pages

- REST `GET /plants/{name}` · [`crates/api/src/main.rs:12`](../../../crates/api/src/main.rs#L12)
- REST `GET /tips` · [`crates/api/src/main.rs:13`](../../../crates/api/src/main.rs#L13)

## Uses

- [crate `guide`](guide.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · binary"):::this
  crate__guide("crate guide · library")
  crate__api --> crate__guide
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__api ["crate api · binary"]
    crate__api__plants["module plants"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::plants`](api/plants.md) · Reads the plants. · uses 0, used by 0
