---
type: Part
title: "module library-desk::books"
description: "The pages of the books."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::books`

# module `library-desk::books`

- Kind: module
- Code: [`src/books/mod.rs`](../../../../src/books/mod.rs)

## What it does

> The pages of the books.

## Entry points and pages

- REST `GET /books` · [module `library-desk::books::pages`](books/pages.md) · [`src/books/mod.rs:16`](../../../../src/books/mod.rs#L16)
- REST `GET /books/{id}` · [module `library-desk::books::pages`](books/pages.md) · [`src/books/mod.rs:17`](../../../../src/books/mod.rs#L17)
- REST `POST /books` · [module `library-desk::books::pages`](books/pages.md) · [`src/books/mod.rs:16`](../../../../src/books/mod.rs#L16)
- REST `POST /books/search` · [module `library-desk::books::search`](books/search.md) · [`src/books/mod.rs:18`](../../../../src/books/mod.rs#L18)
- Page `books/list.html` · [module `library-desk::books::pages`](books/pages.md) · [`src/books/pages.rs:14`](../../../../src/books/pages.rs#L14)
- Page `books/show.html` · [module `library-desk::books::pages`](books/pages.md) · [`src/books/pages.rs:21`](../../../../src/books/pages.rs#L21)

## Uses

- [module `library-desk::clock`](clock.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:7`](../../../../src/books/pages.rs#L7)
- [module `library-desk::error`](error.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:8`](../../../../src/books/pages.rs#L8)
- [module `library-desk::paths`](paths.md) · approximate · `use` line, path in the code · [`src/books/mod.rs:6`](../../../../src/books/mod.rs#L6)
- [module `library-desk::session`](session.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:9`](../../../../src/books/pages.rs#L9)
- [module `library-desk::shelf`](shelf.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:10`](../../../../src/books/pages.rs#L10)
- [module `library-desk::state`](state.md) · approximate · `use` line, and 2 relations of parts inside · [`src/books/mod.rs:7`](../../../../src/books/mod.rs#L7)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `library-desk::routes`](routes.md) · approximate · `use` line, path in the code · [`src/routes.rs:10`](../../../../src/routes.rs#L10)

## Addresses to check

- `/books`, `/books/search`, `/books/{id}`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 5 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__library_desk__clock["module clock"]:::outside
  crate__library_desk__error["module error"]:::outside
  crate__library_desk__session["module session"]:::outside
  crate__library_desk__shelf["module shelf"]:::outside
  crate__library_desk__state["module state"]:::outside
  subgraph crate__library_desk__books ["module books"]
    crate__library_desk__books__pages["module pages"]
    crate__library_desk__books__search["module search"]
  end
  crate__library_desk__books__pages -.-> crate__library_desk__clock
  crate__library_desk__books__pages -.-> crate__library_desk__error
  crate__library_desk__books__pages -.-> crate__library_desk__session
  crate__library_desk__books__pages -.-> crate__library_desk__shelf
  crate__library_desk__books__pages -.-> crate__library_desk__state
  crate__library_desk__books__search -.-> crate__library_desk__state
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `library-desk::books::pages`](books/pages.md) · The list of the books, one book and a new book. · uses 5, used by 0
- [module `library-desk::books::search`](books/search.md) · The search in the titles. · uses 1, used by 0
