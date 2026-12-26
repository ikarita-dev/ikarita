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

- Prisma schemas with no single provider
  - [`b/prisma/schema/one.prisma`](../../b/prisma/schema/one.prisma)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- database packages that do not name their engine
  - [`b/package.json:1`](../../b/package.json#L1)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

0 of 9 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app__a("library a")
  js_app__b("library b")
  js_app__c("library c")
  js_app__a --> data_store__database_postgresql
  js_app__c --> data_store__database_postgresql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [library `a`](js-app/a.md) · An App with one Prisma schema. · uses 1, used by 0
- [library `b`](js-app/b.md) · An App with two Prisma schemas of two providers. · uses 0, used by 0
- [library `c`](js-app/c.md) · An App with a driver of PostgreSQL. · uses 1, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 2
