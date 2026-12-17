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
- calls over the network
- calls through a trait
- database packages that do not name their engine
  - [`b/package.json:1`](../../b/package.json#L1)
- entry points of frameworks with no pattern
- external services and databases outside Cloudflare
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

0 of 9 parts have no description in the code.

The description of a part is its doc comment in the code.

## The top of the repository

The top of the repository has 3 parts and 0 relations.

```mermaid
flowchart TB
  js_app__a("library a")
  js_app__b("library b")
  js_app__c("library c")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [library `a`](js-app/a.md) · An App with one Prisma schema. · uses 0, used by 0
- [library `b`](js-app/b.md) · An App with two Prisma schemas of two providers. · uses 0, used by 0
- [library `c`](js-app/c.md) · An App with a driver of PostgreSQL. · uses 0, used by 0
