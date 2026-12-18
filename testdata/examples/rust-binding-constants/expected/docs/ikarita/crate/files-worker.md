---
type: Part
title: "crate files-worker"
description: "The Worker that keeps the files."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `files-worker`

# crate `files-worker`

- Kind: crate
- Output: Worker
- Code: [`src/lib.rs`](../../../src/lib.rs)
- Tags: `worker`

## What it does

> The Worker that keeps the files.

## Entry points and pages

- Worker `fetch` · [`src/lib.rs:19`](../../../src/lib.rs#L19)

## Uses

- [D1 database `files`](../data-store/d1-files.md) · exact · binding `DB` · [`src/lib.rs:21`](../../../src/lib.rs#L21)
- [KV namespace `CACHE`](../data-store/kv-+cache.md) · exact · 1 relation of a part inside · [`src/cache.rs:7`](../../../src/cache.rs#L7)
- [queue `file-jobs`](../data-store/queue-file-jobs.md) · exact · binding `JOBS` · [`src/lib.rs:22`](../../../src/lib.rs#L22)
- [R2 bucket `files`](../data-store/r2-files.md) · exact · 1 relation of a part inside · [`src/files.rs:9`](../../../src/files.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker"):::this
  data_store__d1_files[("D1 database files")]
  data_store__kv__Pcache[("KV namespace CACHE")]
  data_store__queue_file_jobs[("queue file-jobs")]
  data_store__r2_files[("R2 bucket files")]
  crate__files_worker --> data_store__d1_files
  crate__files_worker --> data_store__kv__Pcache
  crate__files_worker --> data_store__queue_file_jobs
  crate__files_worker --> data_store__r2_files
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__kv__Pcache[("KV namespace CACHE")]:::outside
  data_store__r2_files[("R2 bucket files")]:::outside
  subgraph crate__files_worker ["crate files-worker · Worker"]
    crate__files_worker__bad["module bad"]
    crate__files_worker__cache["module cache"]
    crate__files_worker__config["module config"]
    crate__files_worker__files["module files"]
  end
  crate__files_worker__cache --> data_store__kv__Pcache
  crate__files_worker__cache -.-> crate__files_worker__config
  crate__files_worker__files -.-> crate__files_worker__config
  crate__files_worker__files --> data_store__r2_files
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `files-worker::bad`](files-worker/bad.md) · Names of bindings that the map cannot know. · uses 0, used by 0
- [module `files-worker::cache`](files-worker/cache.md) · Keeps the answers for a short time. · uses 2, used by 0
- [module `files-worker::files`](files-worker/files.md) · Reads and writes the files. · uses 2, used by 0

### Row 2

- [module `files-worker::config`](files-worker/config.md) · The names of the bindings. · uses 0, used by 2
