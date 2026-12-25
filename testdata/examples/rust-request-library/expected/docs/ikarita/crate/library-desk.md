---
type: Part
title: "crate library-desk"
description: "The desk of a small lending library."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `library-desk`

# crate `library-desk`

- Kind: crate
- Output: binary
- Code: [`src/main.rs`](../../../src/main.rs)
- Tags: `askama`, `axum`, `sqlx`

## What it does

The `description` in `Cargo.toml`: The desk of a small lending library.

The doc comment:

> The server of the desk, and its report.

## Entry points and pages

- REST `ANY /*` · [module `library-desk::routes`](library-desk/routes.md) · [`src/routes.rs:26`](../../../src/routes.rs#L26)
- REST `DELETE /loans/{id}` · [module `library-desk::loans`](library-desk/loans.md) · [`src/loans/mod.rs:15`](../../../src/loans/mod.rs#L15)
- REST `GET /` · [module `library-desk::routes`](library-desk/routes.md) · [`src/routes.rs:18`](../../../src/routes.rs#L18)
- REST `GET /admin/export/{table}` · [module `library-desk::admin`](library-desk/admin.md) · [`src/admin.rs:16`](../../../src/admin.rs#L16)
- REST `GET /admin/late` · [module `library-desk::admin`](library-desk/admin.md) · [`src/admin.rs:26`](../../../src/admin.rs#L26)
- REST `GET /admin/visits` · [module `library-desk::admin`](library-desk/admin.md) · [`src/admin.rs:15`](../../../src/admin.rs#L15)
- REST `GET /books` · [module `library-desk::books::pages`](library-desk/books/pages.md) · [`src/books/mod.rs:16`](../../../src/books/mod.rs#L16)
- REST `GET /books/{id}` · [module `library-desk::books::pages`](library-desk/books/pages.md) · [`src/books/mod.rs:17`](../../../src/books/mod.rs#L17)
- REST `GET /members` · [module `library-desk::members`](library-desk/members.md) · [`src/members/mod.rs:26`](../../../src/members/mod.rs#L26)
- REST `POST /books` · [module `library-desk::books::pages`](library-desk/books/pages.md) · [`src/books/mod.rs:16`](../../../src/books/mod.rs#L16)
- REST `POST /books/search` · [module `library-desk::books::search`](library-desk/books/search.md) · [`src/books/mod.rs:18`](../../../src/books/mod.rs#L18)
- REST `POST /loans` · [module `library-desk::loans`](library-desk/loans.md) · [`src/loans/mod.rs:14`](../../../src/loans/mod.rs#L14)
- REST `POST /members/{id}/remind` · [module `library-desk::members`](library-desk/members.md) · [`src/members/mod.rs:27`](../../../src/members/mod.rs#L27)
- Page `books/list.html` · [module `library-desk::books::pages`](library-desk/books/pages.md) · [`src/books/pages.rs:14`](../../../src/books/pages.rs#L14)
- Page `books/show.html` · [module `library-desk::books::pages`](library-desk/books/pages.md) · [`src/books/pages.rs:21`](../../../src/books/pages.rs#L21)
- Page `members/list.html` · [module `library-desk::members`](library-desk/members.md) · [`src/members/mod.rs:18`](../../../src/members/mod.rs#L18)
- Page `not_found.html` · [module `library-desk::routes`](library-desk/routes.md) · [`src/routes.rs:13`](../../../src/routes.rs#L13)

## Uses

- [crate `ledger`](ledger.md) · exact · Cargo dependency, and 3 relations of parts inside · [`Cargo.toml:14`](../../../Cargo.toml#L14)
- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx`, and 7 relations of parts inside · [`Cargo.toml:15`](../../../Cargo.toml#L15)

## Used by

None.

## Addresses to check

- `crates/ledger/src/late.sql`: `/admin/late`
- `queries/count_visits.sql`: `/admin/visits`
- `templates/books/list.html`: `/books`
- `templates/books/show.html`: `/books/{id}`
- `templates/layout.html`: `/books`, `/books/{id}`, `/members`
- `templates/members/list.html`: `/members`
- `templates/not_found.html`: `/*`
- `templates/parts/book_row.html`: `/books`, `/books/{id}`

## Neighbours

```mermaid
flowchart TB
  crate__ledger("crate ledger · library")
  crate__library_desk("crate library-desk · binary"):::this
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  crate__library_desk --> crate__ledger
  crate__library_desk --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 14 parts inside, 2 related parts outside and 39 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `library-desk::report`](library-desk/report.md) · The report of the day. · uses 3, used by 0
- [module `library-desk::routes`](library-desk/routes.md) · All the routes of the desk. · uses 7, used by 0

### Row 2

- [module `library-desk::admin`](library-desk/admin.md) · The pages for the people who run the library. · uses 5, used by 1
- [module `library-desk::books`](library-desk/books.md) · The pages of the books. · uses 6, used by 1
- [module `library-desk::loans`](library-desk/loans.md) · The loans: a book goes out and comes back. · uses 4, used by 1
- [module `library-desk::session`](library-desk/session.md) · Who works at the desk. · uses 2, used by 3

### Row 3

- [module `library-desk::notify`](library-desk/notify.md) · Two ways to tell a member something. · uses 2, used by 1
- [module `library-desk::state`](library-desk/state.md) · What each handler gets. · uses 4, used by 7

### Row 4

- [module `library-desk::clock`](library-desk/clock.md) · The time as the desk shows it. · uses 0, used by 3
- [module `library-desk::error`](library-desk/error.md) · The error of the desk. · uses 1, used by 5
- [module `library-desk::members`](library-desk/members.md) · The pages of the members. · uses 4, used by 3
- [module `library-desk::paths`](library-desk/paths.md) · The paths that more than one file uses. · uses 0, used by 2
- [module `library-desk::shelf`](library-desk/shelf.md) · The books on the shelf. · uses 1, used by 2
- [static folder `static`](library-desk/static-folder-static.md) · Static folder: files `2 .js, 1 .css`. · uses 0, used by 1
