---
type: Part
title: "crate api-two"
description: "The API."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api-two`

# crate `api-two`

- Kind: crate
- Output: Worker
- Code: [`two/crates/api/src/lib.rs`](../../../two/crates/api/src/lib.rs)
- Tags: `worker`

## What it does

> The API.

## Entry points and pages

None.

## Uses

- [Vite website `two`](../js-app/two.md) · approximate · serves `dist` · [`two/wrangler.jsonc:3`](../../../two/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__api_two("crate api-two · Worker"):::this
  js_app__two("Vite website two · website")
  crate__api_two -.-> js_app__two
  classDef this stroke-width:3px
```
