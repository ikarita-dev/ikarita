---
type: Part
title: "module files-worker::files"
description: "Reads and writes the files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `files-worker`](../files-worker.md) › module `files-worker::files`

# module `files-worker::files`

- Kind: module
- Code: [`src/files.rs`](../../../../src/files.rs)

## What it does

> Reads and writes the files.

## Entry points and pages

None.

## Uses

- [module `files-worker::config`](config.md) · approximate · `use` line · [`src/files.rs:5`](../../../../src/files.rs#L5)
- [R2 bucket `files`](../../data-store/r2-files.md) · exact · binding `FILES` · [`src/files.rs:9`](../../../../src/files.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__files_worker__config["module config"]
  crate__files_worker__files["module files"]:::this
  data_store__r2_files[("R2 bucket files")]:::outside
  crate__files_worker__files -.-> crate__files_worker__config
  crate__files_worker__files --> data_store__r2_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
