---
type: Part
title: "module app-worker::items"
description: "Reads the items from the database."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `app-worker`](../app-worker.md) › module `app-worker::items`

# module `app-worker::items`

- Kind: module
- Code: [`crates/app-worker/src/items.rs`](../../../../crates/app-worker/src/items.rs)

## What it does

> Reads the items from the database.

## Entry points and pages

None.

## Uses

- [D1 database `app`](../../data-store/d1-app.md) · exact · binding `DB` · [`crates/app-worker/src/items.rs:7`](../../../../crates/app-worker/src/items.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_app[("D1 database app")]:::outside
  crate__app_worker__items["module items"]:::this
  crate__app_worker__items --> data_store__d1_app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
