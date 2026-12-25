---
type: Part
title: "module library-desk::members"
description: "The pages of the members."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::members`

# module `library-desk::members`

- Kind: module
- Code: [`src/members/mod.rs`](../../../../src/members/mod.rs)

## What it does

> The pages of the members.

## Entry points and pages

- REST `GET /members` · [`src/members/mod.rs:26`](../../../../src/members/mod.rs#L26)
- REST `POST /members/{id}/remind` · [`src/members/mod.rs:27`](../../../../src/members/mod.rs#L27)
- Page `members/list.html` · [`src/members/mod.rs:18`](../../../../src/members/mod.rs#L18)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`src/members/store.rs:3`](../../../../src/members/store.rs#L3)
- [module `library-desk::clock`](clock.md) · approximate · `use` line, path in the code · [`src/members/mod.rs:9`](../../../../src/members/mod.rs#L9)
- [module `library-desk::error`](error.md) · approximate · `use` line · [`src/members/mod.rs:10`](../../../../src/members/mod.rs#L10)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/members/mod.rs:11`](../../../../src/members/mod.rs#L11)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `library-desk::notify`](notify.md) · approximate · `use` line · [`src/notify.rs:5`](../../../../src/notify.rs#L5)
- [module `library-desk::routes`](routes.md) · approximate · `use` line, path in the code · [`src/routes.rs:10`](../../../../src/routes.rs#L10)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/state.rs:7`](../../../../src/state.rs#L7)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__clock["module clock"]
  crate__library_desk__error["module error"]
  crate__library_desk__members["module members"]:::this
  crate__library_desk__notify["module notify"]
  crate__library_desk__routes["module routes"]
  crate__library_desk__state["module state"]
  crate__library_desk__members --> data_store__database_postgresql
  crate__library_desk__members -.-> crate__library_desk__clock
  crate__library_desk__members -.-> crate__library_desk__error
  crate__library_desk__members -.-> crate__library_desk__state
  crate__library_desk__notify -.-> crate__library_desk__members
  crate__library_desk__routes -.-> crate__library_desk__members
  crate__library_desk__state -.-> crate__library_desk__members
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph crate__library_desk__members ["module members"]
    crate__library_desk__members__store["module store"]
  end
  crate__library_desk__members__store --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `library-desk::members::store`](members/store.md) · Where the members are. · uses 1, used by 0
