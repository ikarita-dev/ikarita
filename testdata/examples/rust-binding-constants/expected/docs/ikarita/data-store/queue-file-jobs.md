---
type: Part
title: "queue file-jobs"
description: "Queue: binding `JOBS`, queue name `file-jobs`."
x-ikarita-format: "1"
---

[Map](../README.md) › queue `file-jobs`

# queue `file-jobs`

- Kind: queue
- Code: [`wrangler.toml:19`](../../../wrangler.toml#L19)

## Used for

- [crate `files-worker`](../crate/files-worker.md): The Worker that keeps the files. Binding `JOBS`.

## What it does

- Binding: `JOBS`
- Queue name: `file-jobs`
- Producer: `files-worker`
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

- [crate `files-worker`](../crate/files-worker.md) · exact · binding `JOBS` · [`src/lib.rs:22`](../../../src/lib.rs#L22)

## Neighbours

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker")
  data_store__queue_file_jobs[("queue file-jobs")]:::this
  crate__files_worker --> data_store__queue_file_jobs
  classDef this stroke-width:3px
```
