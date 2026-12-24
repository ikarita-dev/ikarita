---
type: Part
title: "module library-desk::books::pages"
description: "The list of the books, one book and a new book."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `library-desk`](../../library-desk.md) › [module `library-desk::books`](../books.md) › module `library-desk::books::pages`

# module `library-desk::books::pages`

- Kind: module
- Code: [`src/books/pages.rs`](../../../../../src/books/pages.rs)

## What it does

> The list of the books, one book and a new book.

## Entry points and pages

- REST `GET /books` · [`src/books/mod.rs:16`](../../../../../src/books/mod.rs#L16)
- REST `GET /books/{id}` · [`src/books/mod.rs:17`](../../../../../src/books/mod.rs#L17)
- REST `POST /books` · [`src/books/mod.rs:16`](../../../../../src/books/mod.rs#L16)
- Page `books/list.html` · [`src/books/pages.rs:14`](../../../../../src/books/pages.rs#L14)
- Page `books/show.html` · [`src/books/pages.rs:21`](../../../../../src/books/pages.rs#L21)

## Uses

- [module `library-desk::clock`](../clock.md) · approximate · `use` line, path in the code · [`src/books/pages.rs:7`](../../../../../src/books/pages.rs#L7)
- [module `library-desk::error`](../error.md) · approximate · `use` line · [`src/books/pages.rs:8`](../../../../../src/books/pages.rs#L8)
- [module `library-desk::session`](../session.md) · approximate · `use` line · [`src/books/pages.rs:9`](../../../../../src/books/pages.rs#L9)
- [module `library-desk::shelf`](../shelf.md) · approximate · `use` line · [`src/books/pages.rs:10`](../../../../../src/books/pages.rs#L10)
- [module `library-desk::state`](../state.md) · approximate · `use` line · [`src/books/pages.rs:11`](../../../../../src/books/pages.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__books__pages["module pages"]:::this
  crate__library_desk__clock["module clock"]:::outside
  crate__library_desk__error["module error"]:::outside
  crate__library_desk__session["module session"]:::outside
  crate__library_desk__shelf["module shelf"]:::outside
  crate__library_desk__state["module state"]:::outside
  crate__library_desk__books__pages -.-> crate__library_desk__clock
  crate__library_desk__books__pages -.-> crate__library_desk__error
  crate__library_desk__books__pages -.-> crate__library_desk__session
  crate__library_desk__books__pages -.-> crate__library_desk__shelf
  crate__library_desk__books__pages -.-> crate__library_desk__state
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
