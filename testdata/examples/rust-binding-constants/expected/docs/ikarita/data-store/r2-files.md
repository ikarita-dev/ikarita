---
type: Part
title: "R2 bucket files"
description: "R2 bucket: binding `FILES`, bucket name `files`."
x-ikarita-format: "1"
---

[Map](../README.md) › R2 bucket `files`

# R2 bucket `files`

- Kind: R2 bucket
- Code: [`wrangler.toml:11`](../../../wrangler.toml#L11)

## Used for

`files-worker ›`

- [module `files-worker::files`](../crate/files-worker/files.md): Reads and writes the files. Binding `FILES`.

## What it does

- Binding: `FILES`
- Bucket name: `files`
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

- [crate `files-worker`](../crate/files-worker.md) · exact · 1 relation of a part inside · [`src/files.rs:9`](../../../src/files.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker")
  data_store__r2_files[("R2 bucket files")]:::this
  crate__files_worker --> data_store__r2_files
  classDef this stroke-width:3px
```
