---
type: Part
title: "module library-desk::session"
description: "Who works at the desk."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::session`

# module `library-desk::session`

- Kind: module
- Code: [`src/session.rs`](../../../../src/session.rs)

## What it does

> Who works at the desk.

## Entry points and pages

None.

## Uses

- [module `library-desk::error`](error.md) · approximate · `use` line · [`src/session.rs:6`](../../../../src/session.rs#L6)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/session.rs:7`](../../../../src/session.rs#L7)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `library-desk::admin`](admin.md) · approximate · `use` line · [`src/admin.rs:8`](../../../../src/admin.rs#L8)
- [module `library-desk::books`](books.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:9`](../../../../src/books/pages.rs#L9)
- [module `library-desk::loans`](loans.md) · approximate · `use` line · [`src/loans/mod.rs:9`](../../../../src/loans/mod.rs#L9)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/books`, `/loans`

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__admin["module admin"]
  crate__library_desk__books["module books"]
  crate__library_desk__error["module error"]
  crate__library_desk__loans["module loans"]
  crate__library_desk__session["module session"]:::this
  crate__library_desk__state["module state"]
  crate__library_desk__admin -.-> crate__library_desk__session
  crate__library_desk__books -.-> crate__library_desk__session
  crate__library_desk__loans -.-> crate__library_desk__session
  crate__library_desk__session -.-> crate__library_desk__error
  crate__library_desk__session -.-> crate__library_desk__state
  classDef this stroke-width:3px
```
