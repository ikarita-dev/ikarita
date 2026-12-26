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
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- environment variables with a name that is not a fixed text
  - [`go/report/report.go:15`](../../go/report/report.go#L15)
  - [`rust/src/not.rs:7`](../../rust/src/not.rs#L7)
  - [`web/src/not.ts:3`](../../web/src/not.ts#L3)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

7 of 18 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `web/src/bun.ts`](js-app/web/src/bun~2ets.md) · [`web/src/bun.ts`](../../web/src/bun.ts)
- [TypeScript file `web/src/deno.ts`](js-app/web/src/deno~2ets.md) · [`web/src/deno.ts`](../../web/src/deno.ts)
- [TypeScript file `web/src/destructure.ts`](js-app/web/src/destructure~2ets.md) · [`web/src/destructure.ts`](../../web/src/destructure.ts)
- [TypeScript file `web/src/meta.ts`](js-app/web/src/meta~2ets.md) · [`web/src/meta.ts`](../../web/src/meta.ts)
- [TypeScript file `web/src/not.ts`](js-app/web/src/not~2ets.md) · [`web/src/not.ts`](../../web/src/not.ts)
- [TypeScript file `web/src/process.ts`](js-app/web/src/process~2ets.md) · [`web/src/process.ts`](../../web/src/process.ts)
- [TypeScript file `web/src/worker.ts`](js-app/web/src/worker~2ets.md) · [`web/src/worker.ts`](../../web/src/worker.ts)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  crate__forms("crate forms · library")
  go_module__go{{"Go module go"}}
  js_app__web("library web")
  outside_service__service_stripe[/"payment service Stripe"/]
  crate__forms --> outside_service__service_stripe
  go_module__go --> outside_service__service_stripe
  js_app__web --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [crate `forms`](crate/forms.md) · library · Each form of a variable in Rust. · uses 1, used by 0
- [Go module `go`](go-module/go.md) · Command forms reads each form of a variable in Go. · uses 1, used by 0
- [library `web`](js-app/web.md) · Each form of a variable in JavaScript. · uses 1, used by 0

### Row 2

- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 3
