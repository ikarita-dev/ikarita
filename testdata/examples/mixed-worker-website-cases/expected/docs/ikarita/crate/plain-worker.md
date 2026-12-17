---
type: Part
title: "crate plain-worker"
description: "The Worker of a plain website."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `plain-worker`

# crate `plain-worker`

- Kind: crate
- Output: Worker
- Code: [`worker/src/lib.rs`](../../../worker/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker of a plain website.

## Entry points and pages

None.

## Uses

- [website `web`](../js-app/web.md) · exact · serves `../web` · [`worker/wrangler.toml:4`](../../../worker/wrangler.toml#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__plain_worker("crate plain-worker · Worker"):::this
  js_app__web("website web · website")
  crate__plain_worker --> js_app__web
  classDef this stroke-width:3px
```
