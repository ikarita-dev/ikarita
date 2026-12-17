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
- environment variables with a name that is not a fixed text
  - [`go/report/report.go:15`](../../go/report/report.go#L15)
  - [`rust/src/not.rs:7`](../../rust/src/not.rs#L7)
  - [`web/src/not.ts:3`](../../web/src/not.ts#L3)
- external services and databases outside Cloudflare
- net/http routes on a mux that the map does not know by its type or its constructor
- routes of worker::Router
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- which Rust code a cfg condition or a feature turns off

## Descriptions

7 of 18 parts have no description in the code.

The description of a part is its doc comment in the code.

- [TypeScript file `web/src/bun.ts`](js-app/web/src/bun~2ets.md) · [`web/src/bun.ts`](../../web/src/bun.ts)
- [TypeScript file `web/src/deno.ts`](js-app/web/src/deno~2ets.md) · [`web/src/deno.ts`](../../web/src/deno.ts)
- [TypeScript file `web/src/destructure.ts`](js-app/web/src/destructure~2ets.md) · [`web/src/destructure.ts`](../../web/src/destructure.ts)
- [TypeScript file `web/src/meta.ts`](js-app/web/src/meta~2ets.md) · [`web/src/meta.ts`](../../web/src/meta.ts)
- [TypeScript file `web/src/not.ts`](js-app/web/src/not~2ets.md) · [`web/src/not.ts`](../../web/src/not.ts)
- [TypeScript file `web/src/process.ts`](js-app/web/src/process~2ets.md) · [`web/src/process.ts`](../../web/src/process.ts)
- [TypeScript file `web/src/worker.ts`](js-app/web/src/worker~2ets.md) · [`web/src/worker.ts`](../../web/src/worker.ts)

## The top of the repository

The top of the repository has 3 parts and 0 relations.

```mermaid
flowchart TB
  crate__forms("crate forms · library")
  go_module__go{{"Go module go"}}
  js_app__web("library web")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `forms`](crate/forms.md) · library · Each form of a variable in Rust. · uses 0, used by 0
- [Go module `go`](go-module/go.md) · Command forms reads each form of a variable in Go. · uses 0, used by 0
- [library `web`](js-app/web.md) · Each form of a variable in JavaScript. · uses 0, used by 0
