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

## Descriptions

1 of 13 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `web/src`](js-app/web/src.md) · [`web/src/mail.ts`](../../web/src/mail.ts)

## The top of the repository

The top of the repository has 9 parts and 7 relations.

```mermaid
flowchart TB
  crate__api("crate api · library")
  crate__shared("crate shared · library")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  go_module__tools_mailer{{"Go module tools/mailer"}}
  js_app__web("Vite website web")
  outside_service__service_posthog[/"analytics service PostHog"/]
  outside_service__service_sendgrid[/"email service SendGrid"/]
  outside_service__service_smtp[/"e-mail server SMTP"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  crate__api --> crate__shared
  crate__api --> data_store__database_postgresql
  crate__api --> outside_service__service_stripe
  go_module__tools_mailer --> outside_service__service_sendgrid
  js_app__web --> outside_service__service_posthog
  js_app__web --> outside_service__service_smtp
  js_app__web --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [crate `api`](crate/api.md) · library · The API of the shop. · uses 3, used by 0
- [Go module `tools/mailer`](go-module/tools-mailer.md) · Command mailer sends the mails of the shop. · uses 1, used by 0
- [Vite website `web`](js-app/web.md) · The shop website. · uses 3, used by 0

### Row 2

- [crate `shared`](crate/shared.md) · library · The types that the API and the tools share. · uses 0, used by 1

### Row 3

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1

### Row 4

- [analytics service `PostHog`](outside-service/service-posthog.md) · Analytics service. · uses 0, used by 1
- [email service `SendGrid`](outside-service/service-sendgrid.md) · Email service. · uses 0, used by 1
- [e-mail server `SMTP`](outside-service/service-smtp.md) · E-mail server. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 2
