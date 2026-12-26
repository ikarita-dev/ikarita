---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- binding names that are not a string literal or a string constant
  - [`src/bad.rs:12`](../../src/bad.rs#L12)
  - [`src/bad.rs:13`](../../src/bad.rs#L13)
  - [`src/bad.rs:15`](../../src/bad.rs#L15)
  - [`src/bad.rs:16`](../../src/bad.rs#L16)
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

0 of 5 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  crate__files_worker("crate files-worker · Worker")
  data_store__d1_files[("D1 database files")]
  data_store__kv__Pcache[("KV namespace CACHE")]
  data_store__queue_file_jobs[("queue file-jobs")]
  data_store__r2_files[("R2 bucket files")]
  crate__files_worker --> data_store__d1_files
  crate__files_worker --> data_store__kv__Pcache
  crate__files_worker --> data_store__queue_file_jobs
  crate__files_worker --> data_store__r2_files
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `files-worker`](crate/files-worker.md) · Worker · The Worker that keeps the files. · uses 4, used by 0

### Row 2

- [D1 database `files`](data-store/d1-files.md) · D1 database: binding `DB`, database name `files`. · uses 0, used by 1
- [KV namespace `CACHE`](data-store/kv-+cache.md) · KV namespace: binding `CACHE`. · uses 0, used by 1
- [queue `file-jobs`](data-store/queue-file-jobs.md) · Queue: binding `JOBS`, queue name `file-jobs`. · uses 0, used by 1
- [R2 bucket `files`](data-store/r2-files.md) · R2 bucket: binding `FILES`, bucket name `files`. · uses 0, used by 1
