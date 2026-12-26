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
- clap commands made with the builder API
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
- whether a Tauri command is registered
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

33 of 149 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [crate `fleet-simulator`](crate/fleet-simulator.md) · [`crates/fleet-simulator/src/main.rs`](../../crates/fleet-simulator/src/main.rs)
- [crate `fleet-telemetry`](crate/fleet-telemetry.md) · [`crates/fleet-telemetry/src/lib.rs`](../../crates/fleet-telemetry/src/lib.rs)
- [Go module `tools/importer`](go-module/tools-importer.md) · [`tools/importer/go.mod`](../../tools/importer/go.mod)
- [Go module `tools/loadgen`](go-module/tools-loadgen.md) · [`tools/loadgen/go.mod`](../../tools/loadgen/go.mod)
- [Go package `tools/importer/internal/parse`](go-module/tools-importer/internal-parse.md) · [`tools/importer/internal/parse/parse.go`](../../tools/importer/internal/parse/parse.go)
- [Go package `tools/loadgen/internal/plan`](go-module/tools-loadgen/internal-plan.md) · [`tools/loadgen/internal/plan/plan.go`](../../tools/loadgen/internal/plan/plan.go)
- [module `fleet-admin::handlers`](crate/fleet-admin/handlers.md) · [`crates/fleet-admin/src/handlers.rs`](../../crates/fleet-admin/src/handlers.rs)
- [module `fleet-admin::routes`](crate/fleet-admin/routes.md) · [`crates/fleet-admin/src/routes.rs`](../../crates/fleet-admin/src/routes.rs)
- [module `fleet-auth::error`](crate/fleet-auth/error.md) · [`crates/fleet-auth/src/error.rs`](../../crates/fleet-auth/src/error.rs)
- [module `fleet-auth::rules`](crate/fleet-auth/rules.md) · [`crates/fleet-auth/src/rules.rs`](../../crates/fleet-auth/src/rules.rs)
- [module `fleet-auth::service`](crate/fleet-auth/service.md) · [`crates/fleet-auth/src/service.rs`](../../crates/fleet-auth/src/service.rs)
- [module `fleet-cli::auth`](crate/fleet-cli/auth.md) · [`crates/fleet-cli/src/auth.rs`](../../crates/fleet-cli/src/auth.rs)
- [module `fleet-config::rules`](crate/fleet-config/rules.md) · [`crates/fleet-config/src/rules.rs`](../../crates/fleet-config/src/rules.rs)
- [module `fleet-config::service`](crate/fleet-config/service.md) · [`crates/fleet-config/src/service.rs`](../../crates/fleet-config/src/service.rs)
- [module `fleet-config::store`](crate/fleet-config/store.md) · [`crates/fleet-config/src/store.rs`](../../crates/fleet-config/src/store.rs)
- [module `fleet-dispatch::auth`](crate/fleet-dispatch/auth.md) · [`crates/fleet-dispatch/src/auth.rs`](../../crates/fleet-dispatch/src/auth.rs)
- [module `fleet-domain::model`](crate/fleet-domain/model.md) · [`crates/fleet-domain/src/model.rs`](../../crates/fleet-domain/src/model.rs)
- [module `fleet-drivers::store`](crate/fleet-drivers/store.md) · [`crates/fleet-drivers/src/store.rs`](../../crates/fleet-drivers/src/store.rs)
- [module `fleet-errors::convert`](crate/fleet-errors/convert.md) · [`crates/fleet-errors/src/convert.rs`](../../crates/fleet-errors/src/convert.rs)
- [module `fleet-errors::store`](crate/fleet-errors/store.md) · [`crates/fleet-errors/src/store.rs`](../../crates/fleet-errors/src/store.rs)
- [module `fleet-geo::convert`](crate/fleet-geo/convert.md) · [`crates/fleet-geo/src/convert.rs`](../../crates/fleet-geo/src/convert.rs)
- [module `fleet-geo::model`](crate/fleet-geo/model.md) · [`crates/fleet-geo/src/model.rs`](../../crates/fleet-geo/src/model.rs)
- [module `fleet-geo::service`](crate/fleet-geo/service.md) · [`crates/fleet-geo/src/service.rs`](../../crates/fleet-geo/src/service.rs)
- [module `fleet-notifications::model`](crate/fleet-notifications/model.md) · [`crates/fleet-notifications/src/model.rs`](../../crates/fleet-notifications/src/model.rs)
- [module `fleet-orders::store`](crate/fleet-orders/store.md) · [`crates/fleet-orders/src/store.rs`](../../crates/fleet-orders/src/store.rs)
- [module `fleet-storage::model`](crate/fleet-storage/model.md) · [`crates/fleet-storage/src/model.rs`](../../crates/fleet-storage/src/model.rs)
- [module `fleet-storage::rules`](crate/fleet-storage/rules.md) · [`crates/fleet-storage/src/rules.rs`](../../crates/fleet-storage/src/rules.rs)
- [module `fleet-storage::service`](crate/fleet-storage/service.md) · [`crates/fleet-storage/src/service.rs`](../../crates/fleet-storage/src/service.rs)
- [module `fleet-tracking::error`](crate/fleet-tracking/error.md) · [`crates/fleet-tracking/src/error.rs`](../../crates/fleet-tracking/src/error.rs)
- [module `fleet-types::error`](crate/fleet-types/error.md) · [`crates/fleet-types/src/error.rs`](../../crates/fleet-types/src/error.rs)
- [module `fleet-types::service`](crate/fleet-types/service.md) · [`crates/fleet-types/src/service.rs`](../../crates/fleet-types/src/service.rs)
- [module `fleet-vehicles::error`](crate/fleet-vehicles/error.md) · [`crates/fleet-vehicles/src/error.rs`](../../crates/fleet-vehicles/src/error.rs)
- [module `fleet-webhooks::auth`](crate/fleet-webhooks/auth.md) · [`crates/fleet-webhooks/src/auth.rs`](../../crates/fleet-webhooks/src/auth.rs)

## The top of the repository

The top of the repository has 31 parts and 140 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `fleet-admin`](crate/fleet-admin.md) · desktop app · The desktop app for the staff of the fleet. · uses 10, used by 0
- [crate `fleet-api`](crate/fleet-api.md) · Worker · Answers the requests of the fleet app and of the partners. · uses 15, used by 0
- [crate `fleet-cli`](crate/fleet-cli.md) · binary · The command-line tool of the staff of the fleet. · uses 8, used by 0
- [crate `fleet-dispatch`](crate/fleet-dispatch.md) · Worker · Gives each new trip to a free driver. · uses 12, used by 0
- [crate `fleet-reports`](crate/fleet-reports.md) · binary · Writes the daily reports of the fleet. · uses 8, used by 0
- [crate `fleet-simulator`](crate/fleet-simulator.md) · binary · No description yet. · uses 6, used by 0

### Row 2

- [crate `fleet-webhooks`](crate/fleet-webhooks.md) · Worker · Receives the calls of the partners and turns them into events. · uses 10, used by 0
- [Go module `tools/importer`](go-module/tools-importer.md) · No description yet. · uses 0, used by 0
- [Go module `tools/loadgen`](go-module/tools-loadgen.md) · No description yet. · uses 0, used by 0

### Row 3

- [crate `fleet-billing`](crate/fleet-billing.md) · library · Bills the customers for each trip. · uses 7, used by 4
- [crate `fleet-drivers`](crate/fleet-drivers.md) · library · Keeps the drivers and their shifts. · uses 5, used by 4
- [crate `fleet-notifications`](crate/fleet-notifications.md) · library · Sends the notices to the customers. · uses 6, used by 2
- [crate `fleet-orders`](crate/fleet-orders.md) · library · Keeps the orders of the customers. · uses 5, used by 7
- [crate `fleet-routing`](crate/fleet-routing.md) · library · Plans the routes of the vehicles. · uses 6, used by 3
- [crate `fleet-tracking`](crate/fleet-tracking.md) · library · Keeps the last position of each vehicle. · uses 8, used by 4

### Row 4

- [crate `fleet-auth`](crate/fleet-auth.md) · library · Checks who the caller is. · uses 6, used by 4
- [crate `fleet-events`](crate/fleet-events.md) · library · Sends the events between the parts of the fleet. · uses 5, used by 7
- [crate `fleet-http-kit`](crate/fleet-http-kit.md) · library · Helpers for the HTTP clients of the fleet. · uses 3, used by 4
- [crate `fleet-vehicles`](crate/fleet-vehicles.md) · library · Keeps the vehicles and their state. · uses 4, used by 5

### Row 5

- [crate `fleet-config`](crate/fleet-config.md) · library · Reads the settings of the fleet. · uses 2, used by 12
- [crate `fleet-domain`](crate/fleet-domain.md) · library · The words of the fleet that each crate shares. · uses 2, used by 12
- [crate `fleet-geo`](crate/fleet-geo.md) · library · Calculates distances and places on the map. · uses 2, used by 4
- [crate `fleet-storage`](crate/fleet-storage.md) · library · Reads and writes the tables and the files. · uses 7, used by 9
- [crate `fleet-telemetry`](crate/fleet-telemetry.md) · library · No description yet. · uses 2, used by 8

### Row 6

- [crate `fleet-errors`](crate/fleet-errors.md) · library · The errors that each crate shares. · uses 1, used by 19
- [crate `fleet-types`](crate/fleet-types.md) · library · The small types that each crate shares. · uses 0, used by 20

### Row 7

- [D1 database `fleet-audit`](data-store/d1-fleet-audit.md) · D1 database: binding `AUDIT`, database name `fleet-audit`. · uses 0, used by 3
- [D1 database `fleet-production`](data-store/d1-fleet-production.md) · D1 database: binding `DB`, database name `fleet-production`. · uses 0, used by 1
- [KV namespace `CACHE`](data-store/kv-+cache.md) · KV namespace: binding `CACHE`. · uses 0, used by 3
- [KV namespace `SESSIONS`](data-store/kv-+sessions.md) · KV namespace: binding `SESSIONS`. · uses 0, used by 2
- [R2 bucket `fleet-files`](data-store/r2-fleet-files.md) · R2 bucket: binding `FILES`, bucket name `fleet-files`. · uses 0, used by 3
