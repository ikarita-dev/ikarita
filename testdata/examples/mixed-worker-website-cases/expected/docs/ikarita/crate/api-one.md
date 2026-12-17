---
type: Part
title: "crate api-one"
description: "The API."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api-one`

# crate `api-one`

- Kind: crate
- Output: Worker
- Code: [`one/crates/api/src/lib.rs`](../../../one/crates/api/src/lib.rs)
- Tags: `worker`

## What it does

> The API.

## Entry points and pages

None.

## Uses

- [Vite website `one`](../js-app/one.md) · exact · serves `dist` · [`one/wrangler.jsonc:3`](../../../one/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__api_one("crate api-one · Worker"):::this
  js_app__one("Vite website one · website")
  crate__api_one --> js_app__one
  classDef this stroke-width:3px
```
