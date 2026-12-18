---
type: Part
title: "D1 database admin"
description: "D1 database: binding `DB`, database name `admin`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `admin`

# D1 database `admin`

- Kind: D1 database
- Code: [`deploy/admin/wrangler.jsonc:6`](../../../deploy/admin/wrangler.jsonc#L6)

## Used for

- [crate `admin-worker`](../crate/admin-worker.md): The Worker of the administrators, deployed from deploy/admin. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `admin`
- Worker: `admin`
- Wrangler file: [`deploy/admin/wrangler.jsonc`](../../../deploy/admin/wrangler.jsonc)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `admin-worker`](../crate/admin-worker.md) · exact · binding `DB` · [`crates/admin-worker/src/lib.rs:8`](../../../crates/admin-worker/src/lib.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__admin_worker("crate admin-worker · Worker")
  data_store__d1_admin[("D1 database admin")]:::this
  crate__admin_worker --> data_store__d1_admin
  classDef this stroke-width:3px
```
