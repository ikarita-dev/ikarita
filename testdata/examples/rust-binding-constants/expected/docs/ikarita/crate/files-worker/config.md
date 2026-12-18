---
type: Part
title: "module files-worker::config"
description: "The names of the bindings."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `files-worker`](../files-worker.md) › module `files-worker::config`

# module `files-worker::config`

- Kind: module
- Code: [`src/config.rs`](../../../../src/config.rs)

## What it does

> The names of the bindings.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `files-worker::cache`](cache.md) · approximate · path in the code · [`src/cache.rs:7`](../../../../src/cache.rs#L7)
- [module `files-worker::files`](files.md) · approximate · `use` line · [`src/files.rs:5`](../../../../src/files.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__files_worker__cache["module cache"]
  crate__files_worker__config["module config"]:::this
  crate__files_worker__files["module files"]
  crate__files_worker__cache -.-> crate__files_worker__config
  crate__files_worker__files -.-> crate__files_worker__config
  classDef this stroke-width:3px
```
