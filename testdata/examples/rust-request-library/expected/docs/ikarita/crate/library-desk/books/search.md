---
type: Part
title: "module library-desk::books::search"
description: "The search in the titles."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `library-desk`](../../library-desk.md) › [module `library-desk::books`](../books.md) › module `library-desk::books::search`

# module `library-desk::books::search`

- Kind: module
- Code: [`src/books/search.rs`](../../../../../src/books/search.rs)

## What it does

> The search in the titles. The function has the name of its module.

## Entry points and pages

- REST `POST /books/search` · [`src/books/mod.rs:18`](../../../../../src/books/mod.rs#L18)

## Uses

- [module `library-desk::state`](../state.md) · approximate · `use` line · [`src/books/search.rs:6`](../../../../../src/books/search.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__books__search["module search"]:::this
  crate__library_desk__state["module state"]:::outside
  crate__library_desk__books__search -.-> crate__library_desk__state
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
