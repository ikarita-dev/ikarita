---
type: Part
title: "module library-desk::loans"
description: "The loans: a book goes out and comes back."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::loans`

# module `library-desk::loans`

- Kind: module
- Code: [`src/loans/mod.rs`](../../../../src/loans/mod.rs)

## What it does

> The loans: a book goes out and comes back.

## Entry points and pages

- REST `DELETE /loans/{id}` · [`src/loans/mod.rs:15`](../../../../src/loans/mod.rs#L15)
- REST `POST /loans` · [`src/loans/mod.rs:14`](../../../../src/loans/mod.rs#L14)

## Uses

- [crate `ledger`](../ledger.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/loans/mod.rs:6`](../../../../src/loans/mod.rs#L6)
- [module `library-desk::error`](error.md) · approximate · `use` line · [`src/loans/mod.rs:8`](../../../../src/loans/mod.rs#L8)
- [module `library-desk::session`](session.md) · approximate · `use` line · [`src/loans/mod.rs:9`](../../../../src/loans/mod.rs#L9)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/loans/mod.rs:10`](../../../../src/loans/mod.rs#L10)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `library-desk::routes`](routes.md) · approximate · `use` line, path in the code · [`src/routes.rs:10`](../../../../src/routes.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ledger("crate ledger · library"):::outside
  crate__library_desk__error["module error"]
  crate__library_desk__loans["module loans"]:::this
  crate__library_desk__routes["module routes"]
  crate__library_desk__session["module session"]
  crate__library_desk__state["module state"]
  crate__library_desk__loans -.-> crate__ledger
  crate__library_desk__loans -.-> crate__library_desk__error
  crate__library_desk__loans -.-> crate__library_desk__session
  crate__library_desk__loans -.-> crate__library_desk__state
  crate__library_desk__routes -.-> crate__library_desk__loans
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
