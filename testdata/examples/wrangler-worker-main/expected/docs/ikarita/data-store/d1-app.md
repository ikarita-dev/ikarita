---
type: Part
title: "D1 database app"
description: "D1 database: binding `DB`, database name `app`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `app`

# D1 database `app`

- Kind: D1 database
- Code: [`wrangler.jsonc:7`](../../../wrangler.jsonc#L7)

## Used for

`app-worker ›`

- [module `app-worker::items`](../crate/app-worker/items.md): Reads the items from the database. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `app`
- Worker: `app`
- Wrangler file: [`wrangler.jsonc`](../../../wrangler.jsonc)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `app-worker`](../crate/app-worker.md) · exact · 1 relation of a part inside · [`crates/app-worker/src/items.rs:7`](../../../crates/app-worker/src/items.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__app_worker("crate app-worker · Worker")
  data_store__d1_app[("D1 database app")]:::this
  crate__app_worker --> data_store__d1_app
  classDef this stroke-width:3px
```
