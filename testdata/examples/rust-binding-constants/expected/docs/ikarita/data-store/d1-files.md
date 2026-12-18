---
type: Part
title: "D1 database files"
description: "D1 database: binding `DB`, database name `files`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `files`

# D1 database `files`

- Kind: D1 database
- Code: [`wrangler.toml:6`](../../../wrangler.toml#L6)

## Used for

- [crate `files-worker`](../crate/files-worker.md): The Worker that keeps the files. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `files`
- Worker: `files-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `files-worker`](../crate/files-worker.md) · exact · binding `DB` · [`src/lib.rs:21`](../../../src/lib.rs#L21)

## Neighbours

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker")
  data_store__d1_files[("D1 database files")]:::this
  crate__files_worker --> data_store__d1_files
  classDef this stroke-width:3px
```
