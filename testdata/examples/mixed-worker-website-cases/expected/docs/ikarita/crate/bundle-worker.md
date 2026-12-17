---
type: Part
title: "crate bundle-worker"
description: "The Worker of pages that the server renders."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `bundle-worker`

# crate `bundle-worker`

- Kind: crate
- Output: Worker
- Code: [`bundle/worker/src/lib.rs`](../../../bundle/worker/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker of pages that the server renders.

## Entry points and pages

None.

## Uses

- [Vite website `bundle`](../js-app/bundle.md) · exact · serves `dist` · [`bundle/wrangler.jsonc:3`](../../../bundle/wrangler.jsonc#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__bundle_worker("crate bundle-worker · Worker"):::this
  js_app__bundle("Vite website bundle · website")
  crate__bundle_worker --> js_app__bundle
  classDef this stroke-width:3px
```
