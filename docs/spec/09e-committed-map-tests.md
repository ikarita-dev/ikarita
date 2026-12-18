---
type: Spec
title: "ikarita v0 spec — the committed map: more examples and the tests"
description: "Gives examples of the paths of the pages, the page of a module with no parts inside and the page of a data store of example-shop, written exactly by the rules of the committed map, and the tests of the committed map."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T11:10:00+09:00" }
---

This file is the fifth of five files on the committed map. It gives
examples of the paths of the pages, continues
[The examples](/spec/09d-committed-map-examples.md) with two more pages of
`example-shop`, byte for byte, and gives the tests of the committed map.
Each example is in a block of `~~~` here; the block is not in the file.

# The paths of the pages

These paths follow the rule of
[The committed map](/spec/09a-committed-map.md) ("The file of each
part").

| Stable name | Path |
| --- | --- |
| `crate:shop-api` | `crate/shop-api.md` |
| `module:shop-api::routes::orders` | `crate/shop-api/routes/orders.md` |
| `crate:xtask@tools/release` | `crate/xtask@tools-release.md` |
| `module:xtask@tools/release::cli` | `crate/xtask@tools-release/cli.md` |
| `crate:xtask@.` | `crate/xtask@@root.md` |
| `module:shop-cli~shop-migrate::plan` | `crate/shop-cli/@shop-migrate/plan.md` |
| `module:shop-api::Cart` and `module:shop-api::cart` | `crate/shop-api/+c+art.md` and `crate/shop-api/cart.md` |
| `module:shop-api::con` | `crate/shop-api/~63on.md` |
| `module:shop-api::index` and `module:shop-api::index::log` | `crate/shop-api/~69ndex.md` and `crate/shop-api/~69ndex/~6cog.md` |
| `module:shop-api::Index` and `module:shop-api::LOG` | `crate/shop-api/+i+ndex.md` and `crate/shop-api/+log.md` |
| `module:shop-api::café` | `crate/shop-api/caf~c3~a9.md` |
| `module:shop-api::` and 120 times `x` | `crate/shop-api/` 80 times `x`, then `~~13f05a0b594787f5.md` |
| `go-module:tools/sync` | `go-module/tools-sync.md` |
| `go-module:tools-sync` | `go-module/tools~2dsync.md` |
| `go-module:.` | `go-module/@root.md` |
| `go-package:tools/sync/internal/supplier` | `go-module/tools-sync/internal-supplier.md` |
| `go-package:tools/sync` (the root package) | `go-module/tools-sync/@root.md` |
| `go-package:tools/sync/cmd/shop-sync` | `go-module/tools-sync/cmd-shop~2dsync.md` |
| `go-package:api.v2` (in `go-module:.`) | `go-module/@root/api~2ev2.md` |
| `d1:shop-production` | `data-store/d1-shop-production.md` |
| `kv:CACHE` | `data-store/kv-+cache.md` |
| `kv:CACHE@workers/a` | `data-store/kv-+cache@workers-a.md` |
| `durable-object:Cart@shop-api` (a `script_name`) | `data-store/durable-object-+c+art@shop~2dapi.md` |

# A module with no parts inside: crate/shop-api/routes/orders.md

Its level is the inside of `module:shop-api::routes`. The `use` lines
are on lines 3, 4 and 5 of `orders.rs`, and on line 3 of `refunds.rs`.

~~~markdown
---
type: Part
title: "module shop-api::routes::orders"
description: "The routes to place an order and to read an order."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `shop-api`](../../shop-api.md) › [module `shop-api::routes`](../routes.md) › module `shop-api::routes::orders`

# module `shop-api::routes::orders`

- Kind: module
- Code: [`crates/shop-api/src/routes/orders.rs`](../../../../../crates/shop-api/src/routes/orders.rs)

## What it does

> The routes to place an order and to read an order.

## Entry points and pages

- REST `GET /orders/{id}` · [`crates/shop-api/src/routes/orders.rs:52`](../../../../../crates/shop-api/src/routes/orders.rs#L52)
- REST `POST /orders` · [`crates/shop-api/src/routes/orders.rs:24`](../../../../../crates/shop-api/src/routes/orders.rs#L24)

## Uses

- [crate `shop-core`](../../shop-core.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:3`](../../../../../crates/shop-api/src/routes/orders.rs#L3)
- [crate `shop-notify`](../../shop-notify.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:5`](../../../../../crates/shop-api/src/routes/orders.rs#L5)
- [module `shop-api::routes::products`](products.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:4`](../../../../../crates/shop-api/src/routes/orders.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `shop-api::routes::refunds`](refunds.md) · approximate · `use` line · [`crates/shop-api/src/routes/refunds.rs:3`](../../../../../crates/shop-api/src/routes/refunds.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_notify("crate shop-notify · library"):::outside
  crate__shop_api__routes__orders["module orders"]:::this
  crate__shop_api__routes__products["module products"]
  crate__shop_api__routes__refunds["module refunds"]
  crate__shop_api__routes__orders -.-> crate__shop_core
  crate__shop_api__routes__orders -.-> crate__shop_notify
  crate__shop_api__routes__orders -.-> crate__shop_api__routes__products
  crate__shop_api__routes__refunds -.-> crate__shop_api__routes__orders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
~~~

The indirect part is `r2:shop-files`, an outside box that
`routes::products` uses. No part of the level uses `routes::refunds`, so
"Used by" has no indirect line.

# A data store: data-store/d1-shop-production.md

The Wrangler file is `crates/shop-api/wrangler.toml` of
[The example repository example-shop](/spec/03f-example-shop.md). The
three modules `migrate`, `orders` and
`products` of `shop-store` name the binding `DB`; `migrate.rs` on line 8.
So `## Used for` (22d, D322) lists the three modules under `shop-store ›`.

~~~markdown
---
type: Part
title: "D1 database shop-production"
description: "D1 database: binding `DB`, database name `shop-production`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `shop-production`

# D1 database `shop-production`

- Kind: D1 database
- Code: [`crates/shop-api/wrangler.toml:9`](../../../crates/shop-api/wrangler.toml#L9)

## Used for

`shop-store ›`

- [module `shop-store::migrate`](../crate/shop-store/migrate.md): No description in the code. Binding `DB`.
- [module `shop-store::orders`](../crate/shop-store/orders.md): Reads and writes the orders. Binding `DB`.
- [module `shop-store::products`](../crate/shop-store/products.md): Reads and writes the products. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `shop-production`
- Environment: `staging: shop-staging`
- Worker: `shop-api`
- Wrangler file: [`crates/shop-api/wrangler.toml`](../../../crates/shop-api/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `shop-store`](../crate/shop-store.md) · exact · 3 relations of parts inside · [`crates/shop-store/src/migrate.rs:8`](../../../crates/shop-store/src/migrate.rs#L8)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__shop_store("crate shop-store · library")
  data_store__d1_shop_production[("D1 database shop-production")]:::this
  crate__shop_store --> data_store__d1_shop_production
  classDef this stroke-width:3px
```
~~~

# Tests

Each example repository has its expected committed map in
`expected/docs/ikarita/`, and the test compares the set of files and the
bytes of each, two times (D77, see
[The example repositories](/spec/03b-example-repositories.md)). The test
gives the core the tool version `0.0.0`, so that an expected README does
not change at each release.

The test also checks, for each written file of each example:

1. The byte rules of [The pictures](/spec/09b-committed-map-pictures.md):
   UTF-8, LF only, one LF at the end, no tab, no space at the end of a
   line, no two empty lines together.
2. The header parses with a YAML library, has exactly the keys of its
   type, in order, and its `description` is the summary of the part.
3. Each relative link of a page names a file that exists: a map file, or
   a file of `repo/`.
4. Each page path has only the characters of the path rule, and no two
   paths are equal after a change to lower case.

The cases that need their own example (`committed-map-names`,
`committed-map-descriptions`, `committed-map-limit`,
`committed-map-safety`, `committed-map-safety-path`) are in the list of
[The small examples](/spec/03d-small-examples.md), "The committed map".
The first three use the procedure above.

## The test of the safety rule

`committed-map-safety` and `committed-map-safety-path` start from a
folder `docs/ikarita/` that already exists in their `repo/`. So they have
their own procedure:

1. Copy `repo/`, with its `docs/ikarita/`, to a new temporary folder.
   Make a git repository there and commit each file, with a fixed author
   and `GIT_CONFIG_GLOBAL=/dev/null`, as the tests of the commands do
   ([The commands: tests](/spec/10e-commands-tests.md)).
2. Run `ikarita map` there, with the tool version `0.0.0` and
   `CI=true`, so that no hook is installed. The test runs the tool in its
   own process (`ikarita::cli::run` with the version `0.0.0`), because
   only a test can give that version (`10a`: no variable sets it).
3. Compare the standard error, line by line, with
   `expected/messages.txt`.
4. Compare the folder `docs/ikarita/` of the temporary folder with
   `expected/docs/ikarita/`: the same set of files, and the same bytes
   in each. A foreign file stays, so it is in the expected folder too.

For `committed-map-safety`, `map` exits 0: the old page and the left
`.ikarita-*.tmp` file are deleted, the empty folder is removed, the
foreign file is kept with one warning `foreign-file`, and a following
`ikarita check` exits 1 with the file in the group `foreign`. For
`committed-map-safety-path`, a foreign file is at the path of a page:
`map` exits 2 with `map-folder-blocked`, `expected/messages.txt` holds
that error line, and `expected/docs/ikarita/` is equal to
`repo/docs/ikarita/`: nothing was written.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D52 | A data store (its facts) |
| D77 | Tests |
| D100, D114 | Tests (`committed-map-limit`) |
| D110, D113 | The two pages |
| D110 | The paths of the pages |

# Related

- [The committed map](/spec/09a-committed-map.md)
- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The example repositories](/spec/03b-example-repositories.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The small examples](/spec/03d-small-examples.md)
