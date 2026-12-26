---
type: Part
title: "module ikarita-reader-rust::patterns::worker_router"
description: "The pattern `worker-router` (04d, \"worker::Router routes\", D364): a chain of method calls whose first receiver is `Router::new()` or `Router::with_data(<data>)`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::worker_router`

# module `ikarita-reader-rust::patterns::worker_router`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/worker_router.rs`](../../../../../crates/reader-rust/src/patterns/worker_router.rs)

## What it does

> The pattern `worker-router` (04d, "worker::Router routes", D364): a
> chain of method calls whose first receiver is `Router::new()` or
> `Router::with_data(<data>)`. Each call of the table with two arguments
> gives one route, `<WORD> <path>`; the other calls (`.run(req, env)`)
> are skipped. The second argument is the handler: when it is a path,
> the step after the item holds it, and the reader moves the route to the
> module of the handler (D365).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/worker_router.rs:12`](../../../../../crates/reader-rust/src/patterns/worker_router.rs#L12)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/worker_router.rs:17`](../../../../../crates/reader-rust/src/patterns/worker_router.rs#L17)
- [module `ikarita-reader-rust::patterns::summary`](summary.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/worker_router.rs:14`](../../../../../crates/reader-rust/src/patterns/worker_router.rs#L14)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/worker_router.rs:15`](../../../../../crates/reader-rust/src/patterns/worker_router.rs#L15)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](../entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:102`](../../../../../crates/reader-rust/src/entries.rs#L102)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__entries["module entries"]:::outside
  crate__ikarita_reader_rust__patterns__summary["module summary"]
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__patterns__worker_Urouter["module worker_router"]:::this
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__patterns__worker_Urouter
  crate__ikarita_reader_rust__patterns__worker_Urouter -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__worker_Urouter -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__patterns__worker_Urouter -.-> crate__ikarita_reader_rust__patterns__summary
  crate__ikarita_reader_rust__patterns__worker_Urouter -.-> crate__ikarita_reader_rust__patterns__syntax
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
