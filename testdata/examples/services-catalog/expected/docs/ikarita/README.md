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

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- calls over the network
- calls through a trait
- entry points of frameworks with no pattern
- external services and databases outside Cloudflare
- net/http routes on a mux that the map does not know by its type or its constructor
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- which Rust code a cfg condition or a feature turns off

## Descriptions

1 of 13 parts has no description in the code.

The description of a part is its doc comment in the code.

- [folder `web/src`](js-app/web/src.md) · [`web/src/mail.ts`](../../web/src/mail.ts)

## The top of the repository

The top of the repository has 4 parts and 1 relation.

```mermaid
flowchart TB
  crate__api("crate api · library")
  crate__shared("crate shared · library")
  go_module__tools_mailer{{"Go module tools/mailer"}}
  js_app__web("Vite website web")
  crate__api --> crate__shared
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `api`](crate/api.md) · library · The API of the shop. · uses 1, used by 0
- [Go module `tools/mailer`](go-module/tools-mailer.md) · Command mailer sends the mails of the shop. · uses 0, used by 0
- [Vite website `web`](js-app/web.md) · The shop website. · uses 0, used by 0

### Row 2

- [crate `shared`](crate/shared.md) · library · The types that the API and the tools share. · uses 0, used by 1
