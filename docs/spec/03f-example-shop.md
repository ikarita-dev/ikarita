---
type: Spec
title: "ikarita v0 spec — the example repository example-shop"
description: "Specifies the content of the example repository example-shop and of its earlier form example-shop-before: the parts, the relations, the descriptions, the lines that the other spec files use, the Wrangler file, and the differences of the pair."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file specifies `example-shop`, the small and complete example
repository of v0, and `example-shop-before`, the same repository at an
earlier time. The form of an example and the way that the tests compare
it are in [Example repositories](/spec/03b-example-repositories.md). Each
text, line number and stable name that another spec file shows for
`example-shop` is in this file. When a file needs one more fact of
`example-shop`, it is added here.

The facts of this file are binding: the builder writes the files of
`repo/` from them, as
[Example repositories](/spec/03b-example-repositories.md) ("How the
builder writes an example") says. Each other content is free, but made
up, and it must not add a part, a relation, an entry point, a page, a
description, a tag or a binding name that this file does not give.

# Purpose

`example-shop` has each kind of v0 except the queue, the KV namespace and
the Durable Object, all three readers, a relation across two readers, and
most patterns. The interactive page of v0 is accepted on this example
(D107). The core and the change view use the pair `example-shop-before`
and `example-shop` (see [The core: the change](/spec/07c-core-change.md)
and [The change view: the compared point](/spec/13a-compared-point.md)).

# Level 1

Level 1 has 9 parts and 12 relations. The table gives the machine values.
The entry points and pages are those of the part and of the parts inside
it, by interface type.

| Stable name | Folder | Outputs | Tags | Entry points and pages |
| --- | --- | --- | --- | --- |
| `crate:shop-api` | `crates/shop-api` | `worker` | `axum`, `rmcp`, `worker` | `rest`: `GET /orders/{id}`, `GET /products`, `POST /orders`, `POST /orders/{id}/refund`; `mcp`: `tool find_product`, `tool place_order`; `worker`: `fetch` |
| `crate:shop-admin` | `crates/shop-admin` | `desktop-app` | `askama`, `tauri` | pages: `pages/orders.html`, `pages/stock.html`; its binary has `desktop`: `command list_orders`, `command set_price` |
| `crate:shop-cli` | `crates/shop-cli` | `binary` | `clap` | `cli`: `shop export`, `shop import` |
| `crate:shop-core` | `crates/shop-core` | `library` | none | none |
| `crate:shop-notify` | `crates/shop-notify` | `library` | none | none |
| `crate:shop-store` | `crates/shop-store` | `library` | `worker` | none |
| `go-module:tools/sync` | `tools/sync` | none | none | none |
| `d1:shop-production` | none | none | none | none |
| `r2:shop-files` | none | none | none | none |

- The root `Cargo.toml` is a virtual manifest with `members =
  ["crates/*"]`. It belongs to no part.
- The relations on level 1: the Cargo dependencies `shop-api` →
  `shop-core`, `shop-notify`, `shop-store`; `shop-admin` → `shop-core`,
  `shop-store`; `shop-cli` → `shop-core`, `shop-store`; `shop-store` →
  `shop-core`; `shop-notify` → `shop-core`; and the bindings
  `shop-store` → `d1:shop-production` (`DB`), `shop-store` →
  `r2:shop-files` (`FILES`), `shop-api` → `r2:shop-files` (`FILES`).

# The parts inside

- `shop-api`: the modules `auth`, `error`, `mcp`, `routes`,
  `routes::orders`, `routes::products`, `routes::refunds`, `state`.
- `shop-core`: `money`, `order`, `pricing`, `product`, `stock`.
- `shop-store`: `files` (a module written inside `src/lib.rs`),
  `migrate`, `orders`, `products`.
- `tools/sync`: the Go packages `.`, `cmd/sync` (`binary`; `cli`:
  `sync`, from the pattern `cobra-command`; tag `cobra`),
  `internal/diff`, `internal/shopapi`, `internal/supplier`.
- `shop-admin`: its binary `binary:crates/shop-admin/src/main.rs` (label
  `shop-admin`), with the commands of `main.rs` (D366, D367).
- `shop-cli` and `shop-notify` have no parts inside.

In all, 32 parts: 30 code parts and 2 data stores. 5 of the 30 code parts
have no description: `crate:shop-notify`, `module:shop-api::state`,
`module:shop-core::money`, `module:shop-store::migrate`,
`go-package:tools/sync/internal/shopapi`.

The committed map of `example-shop` has 35 files: one page for each of
the 32 parts, `README.md`, `.gitattributes` and `.gitignore`. Each count of files of
the commands (for example `35 files` in the line of `check`) counts
`.gitattributes` and `.gitignore` as files.

# The relations inside

| From | Uses |
| --- | --- |
| `shop-api::auth` | `shop-api::error`, `shop-api::state` |
| `shop-api::mcp` | `shop-core`, `shop-api::auth`, `shop-api::error`, `shop-api::state` |
| `shop-api::routes::orders` | `shop-core`, `shop-notify`, `shop-api::routes::products` |
| `shop-api::routes::products` | `shop-core`, `r2:shop-files` (`FILES`) |
| `shop-api::routes::refunds` | `shop-core`, `shop-notify`, `shop-api::routes::orders`, `shop-api::auth`, `shop-api::error`, `shop-api::state` |
| `shop-api::state` | `shop-store` |
| `shop-core::order` | `shop-core::pricing` (a cycle, for the impact view) |
| `shop-core::pricing` | `shop-core::order` |
| `shop-store::files` | `r2:shop-files` (`FILES`) |
| `shop-store::migrate`, `shop-store::orders`, `shop-store::products` | `d1:shop-production` (`DB`); `orders` also `shop-core` |
| `cmd/sync` | `.`, `internal/diff`, `internal/shopapi`, `internal/supplier` |

The relations inside a crate are `use` lines (approximate); those to a
data store are bindings (exact); those of `tools/sync` are Go imports
(exact).

# The use items, the bindings and the imports

These are all the `use` items, binding names and imports that give a
relation. No file of `repo/` has another `use` item, path, binding name
or import that names a crate, a module, a package or a data store of the
repository, except a path from a crate root or a module to a module
inside it (which gives no relation).

| File | Line | Text |
| --- | --- | --- |
| `crates/shop-api/src/auth.rs` | 3; 4 | `use crate::error::ApiError;`; `use crate::state::AppState;` |
| `crates/shop-api/src/mcp.rs` | 3; 4; 5; 6 | `use shop_core::Order;`; `use crate::auth::Caller;`; `use crate::error::ApiError;`; `use crate::state::AppState;` |
| `crates/shop-api/src/routes/orders.rs` | 3; 4; 5 | `use shop_core::Order;`; `use super::products;`; `use shop_notify::Notice;` |
| `crates/shop-api/src/routes/products.rs` | 3; 25 | `use shop_core::Order;`; `env.bucket("FILES")` |
| `crates/shop-api/src/routes/refunds.rs` | 3; 4; 5; 6; 7; 8 | `use super::orders;`; `use shop_core::Order;`; `use shop_notify::Notice;`; `use crate::auth::Caller;`; `use crate::error::ApiError;`; `use crate::state::AppState;` |
| `crates/shop-api/src/state.rs` | 1 | `use shop_store::Store;` |
| `crates/shop-api/src/lib.rs` | 40 | `env.bucket("FILES")` |
| `crates/shop-core/src/order.rs` | 3 | `use crate::pricing::Price;` |
| `crates/shop-core/src/pricing.rs` | 3 | `use crate::order::Order;` |
| `crates/shop-store/src/lib.rs` | 15 | `env.bucket("FILES")`, inside `mod files { … }` |
| `crates/shop-store/src/migrate.rs` | 8 | `env.d1("DB")` |
| `crates/shop-store/src/orders.rs` | 3; 14 | `use shop_core::Order;`; `env.d1("DB")` |
| `crates/shop-store/src/products.rs` | 12 | `env.d1("DB")` |
| `tools/sync/cmd/sync/main.go` | 4; 5; 6; 7 | `"example.com/shop/tools/sync"`; `"example.com/shop/tools/sync/internal/diff"`; `"example.com/shop/tools/sync/internal/shopapi"`; `"example.com/shop/tools/sync/internal/supplier"` |

- `shop_core::Order` names an item of the crate root, so each of these
  `use` items gives a relation to `crate:shop-core`, not to a module.
  `use shop_store::Store;` gives `crate:shop-store`.
- `tools/sync/go.mod` has `module example.com/shop/tools/sync`.
- The crates `shop-admin`, `shop-cli` and `shop-notify` name no crate of
  the repository in their code: their relations are their Cargo
  dependencies only.

# The texts and the lines

The other spec files show these texts and lines. A doc comment is given
as its text; `/` separates two lines.

| File | Lines | Content |
| --- | --- | --- |
| `crates/shop-api/Cargo.toml` | 12, 13, 14 | the dependencies on `shop-core`, `shop-notify`, `shop-store` |
| `crates/shop-api/src/lib.rs` | 1–7 | `//!` The public API of the shop. It answers each request from the web shop / and from agents, checks who the caller is, and gives the work to / `shop-core`. / (empty) / # Bindings / (empty) / The Worker reads the bucket `FILES`. |
| `crates/shop-api/src/lib.rs` | 31, 40 | `#[event(fetch)]`; `env.bucket("FILES")` |
| `crates/shop-api/src/routes/mod.rs` | 1 | `//! The HTTP routes.`; it declares `orders`, `products`, `refunds` and joins their routers with `.merge` |
| `crates/shop-api/src/routes/orders.rs` | 1; 3, 4, 5; 24; 52 | `//! The routes to place an order and to read an order.`; the `use` lines of `shop_core`, `super::products`, `shop_notify`; the path literal of `POST /orders`; of `GET /orders/{id}` |
| `crates/shop-api/src/routes/products.rs` | 18 | the path literal of `GET /products` |
| `crates/shop-api/src/routes/refunds.rs` | 3; 12 | the `use` line of `super::orders`; the path literal of `POST /orders/{id}/refund` |
| `crates/shop-api/src/mcp.rs` | 1; 31; 58 | `//! The MCP server.`; `#[tool]` on `find_product`; `#[tool(name = "place_order")]` |
| `crates/shop-api/src/auth.rs` | 1 | `//! Checks the token of a caller and says if the caller is a customer, a staff member or an agent.` |
| `crates/shop-api/src/error.rs` | 1 | `//! The one error type of the API, and how each error becomes an HTTP answer.` |
| `crates/shop-api/wrangler.toml` | all | below |
| `crates/shop-admin/src/lib.rs` | 1 | `//! The desktop app for the staff of the shop.` |
| `crates/shop-cli/src/main.rs` | 1 | `//! The command-line tool of the shop.`; the clap root has `#[command(name = "shop")]`; the `bin` target is `shop` |
| `crates/shop-core/src/lib.rs` | 1–2 | `//!` The rules of the shop: what an order is, how a price is calculated, and / when a product is in stock. It has no knowledge of HTTP or of the database. |
| `crates/shop-store/Cargo.toml` | 5; 9 | `description = "Reads and writes orders, products and files."` (equal to the first sentence of the doc comment); the dependency on `shop-core` |
| `crates/shop-store/src/lib.rs` | 1–2 | `//!` Reads and writes orders, products and files. It is the only crate that / knows the tables of the database. |
| `crates/shop-store/src/lib.rs` | 10–24 | `mod files { … }`, with `//! Reads and writes the files of the bucket.` on line 11 |
| `crates/shop-store/src/orders.rs` | 1; 3; 14 | `//! Reads and writes the orders.`; `use shop_core::…`; `env.d1("DB")` |
| `crates/shop-store/src/migrate.rs` | 8 | `env.d1("DB")` (no doc comment) |
| `tools/sync/sync.go` | 1 | `// Package sync copies the product list of the supplier into the shop each night.` |
| `tools/sync/internal/shopapi/client.go` | none | the first built file of its package in byte order; no package doc comment |

`crates/shop-api/wrangler.toml` (the numbers are line numbers, not in the
file):

```text
 1 name = "shop-api"
 2 main = "build/worker/shim.mjs"
 3 compatibility_date = "2026-11-01"
 4
 5 [build]
 6 command = "worker-build --release"
 7
 8 [[d1_databases]]
 9 binding = "DB"
10 database_name = "shop-production"
11 database_id = "00000000-0000-0000-0000-000000000001"
12
13 [[r2_buckets]]
14 binding = "FILES"
15 bucket_name = "shop-files"
16
17 [[env.staging.d1_databases]]
18 binding = "DB"
19 database_name = "shop-staging"
20
21 [[env.staging.r2_buckets]]
22 binding = "FILES"
23 bucket_name = "shop-files"
```

So `d1:shop-production` has the facts `binding: DB`, `database-name:
shop-production`, `environment: staging: shop-staging`, `worker:
shop-api`, `wrangler-file: crates/shop-api/wrangler.toml`, and its
`code` is line 9. `r2:shop-files` has `binding: FILES`, `bucket-name:
shop-files`, `environment: staging`, `worker: shop-api`, `wrangler-file:
crates/shop-api/wrangler.toml`, and its `code` is line 14.

# The cases that it covers

- a Worker crate with a Wrangler file in its folder, and an environment
  `staging` with the different database name `shop-staging`;
- library crates that write a binding name (`shop-store`, with a normal
  dependency on `worker`, so with the tag `worker`), so that the join
  gives the relation to the data store;
- a crate with a `description` in `Cargo.toml` (`shop-store`) and crates
  with only a doc comment;
- a binary target whose name is not the package name (`shop` in
  `shop-cli`), with the clap root `#[command(name = "shop")]`, so that
  the labels start with `shop`;
- crates with third-party dependencies that are not in the list of tags
  of the Rust reader (for example `serde` in `shop-core` and in
  `shop-notify`), so they give no tag;
- a build script (`shop-admin`) and a test module (`shop-core::pricing`
  has `#[cfg(test)] mod tests;`), which are not parts;
- a module written inside a file (`shop-store::files`);
- a cycle of two modules (`shop-core::order` and `shop-core::pricing`);
- a Go module with a root package, which gives its description (D112);
- `use` lines between modules and to other crates, and Go imports.

# example-shop-before

`example-shop-before` is `example-shop` at an earlier time. It differs in
these ways, and in no other:

1. It has the crate `shop-legacy-export` in `crates/shop-legacy-export`
   (output `binary`; `cli`: `legacy-export`, from the clap root
   `#[command(name = "legacy-export")]`; a Cargo dependency on
   `shop-store`).
2. It has no `shop-notify`. So `crates/shop-api/Cargo.toml` has no
   dependency on it, and `routes/orders.rs` has no `use` line of
   `shop_notify`.
3. It has no `shop-api::routes::refunds`: `routes/mod.rs` does not
   declare it.
4. `shop-api::mcp` has no `tool place_order`.
5. The doc comments of `shop-core` and of `shop-core::order` are older.
6. `shop-core::pricing` and `shop-store::orders` have a different body.
7. The body of `mod files { … }` in `crates/shop-store/src/lib.rs` is
   different; its span has the same lines, and each other line of that
   file is the same.
8. `crates/shop-api/wrangler.toml` has no `[[env.staging.d1_databases]]`
   (lines 17–20 of the file above are not there). So
   `d1:shop-production` has no fact `environment`.

The expected change data of the pair is in
[The core: the change](/spec/07c-core-change.md).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D107 | Purpose |
| D112 | The parts inside; The cases that it covers |
| D118 | The parts inside (`shop-store::files`) |

# Related

- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The map data: an example](/spec/02e-map-data-example.md)
- [The core: the change](/spec/07c-core-change.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
