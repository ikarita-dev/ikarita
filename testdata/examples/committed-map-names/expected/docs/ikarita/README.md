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

33 of 51 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [module `shop-api::Cart`](crate/shop-api/+c+art.md) · [`crates/shop-api/src/lib.rs:3`](../../crates/shop-api/src/lib.rs#L3)
- [module `shop-api::Index`](crate/shop-api/+i+ndex.md) · [`crates/shop-api/src/lib.rs:35`](../../crates/shop-api/src/lib.rs#L35)
- [module `shop-api::LOG`](crate/shop-api/+log.md) · [`crates/shop-api/src/lib.rs:36`](../../crates/shop-api/src/lib.rs#L36)
- [module `shop-api::aux`](crate/shop-api/~61ux.md) · [`crates/shop-api/src/lib.rs:7`](../../crates/shop-api/src/lib.rs#L7)
- [module `shop-api::café`](crate/shop-api/caf~c3~a9.md) · [`crates/shop-api/src/lib.rs:29`](../../crates/shop-api/src/lib.rs#L29)
- [module `shop-api::cart`](crate/shop-api/cart.md) · [`crates/shop-api/src/lib.rs:4`](../../crates/shop-api/src/lib.rs#L4)
- [module `shop-api::com0`](crate/shop-api/~63om0.md) · [`crates/shop-api/src/lib.rs:9`](../../crates/shop-api/src/lib.rs#L9)
- [module `shop-api::com1`](crate/shop-api/~63om1.md) · [`crates/shop-api/src/lib.rs:10`](../../crates/shop-api/src/lib.rs#L10)
- [module `shop-api::com2`](crate/shop-api/~63om2.md) · [`crates/shop-api/src/lib.rs:11`](../../crates/shop-api/src/lib.rs#L11)
- [module `shop-api::com3`](crate/shop-api/~63om3.md) · [`crates/shop-api/src/lib.rs:12`](../../crates/shop-api/src/lib.rs#L12)
- [module `shop-api::com4`](crate/shop-api/~63om4.md) · [`crates/shop-api/src/lib.rs:13`](../../crates/shop-api/src/lib.rs#L13)
- [module `shop-api::com5`](crate/shop-api/~63om5.md) · [`crates/shop-api/src/lib.rs:14`](../../crates/shop-api/src/lib.rs#L14)
- [module `shop-api::com6`](crate/shop-api/~63om6.md) · [`crates/shop-api/src/lib.rs:15`](../../crates/shop-api/src/lib.rs#L15)
- [module `shop-api::com7`](crate/shop-api/~63om7.md) · [`crates/shop-api/src/lib.rs:16`](../../crates/shop-api/src/lib.rs#L16)
- [module `shop-api::com8`](crate/shop-api/~63om8.md) · [`crates/shop-api/src/lib.rs:17`](../../crates/shop-api/src/lib.rs#L17)
- [module `shop-api::com9`](crate/shop-api/~63om9.md) · [`crates/shop-api/src/lib.rs:18`](../../crates/shop-api/src/lib.rs#L18)
- [module `shop-api::con`](crate/shop-api/~63on.md) · [`crates/shop-api/src/lib.rs:5`](../../crates/shop-api/src/lib.rs#L5)
- [module `shop-api::index`](crate/shop-api/~69ndex.md) · [`crates/shop-api/src/lib.rs:31`](../../crates/shop-api/src/lib.rs#L31)
- [module `shop-api::index::log`](crate/shop-api/~69ndex/~6cog.md) · [`crates/shop-api/src/lib.rs:32`](../../crates/shop-api/src/lib.rs#L32)
- [module `shop-api::log`](crate/shop-api/~6cog.md) · [`crates/shop-api/src/lib.rs:34`](../../crates/shop-api/src/lib.rs#L34)
- [module `shop-api::lpt0`](crate/shop-api/~6cpt0.md) · [`crates/shop-api/src/lib.rs:19`](../../crates/shop-api/src/lib.rs#L19)
- [module `shop-api::lpt1`](crate/shop-api/~6cpt1.md) · [`crates/shop-api/src/lib.rs:20`](../../crates/shop-api/src/lib.rs#L20)
- [module `shop-api::lpt2`](crate/shop-api/~6cpt2.md) · [`crates/shop-api/src/lib.rs:21`](../../crates/shop-api/src/lib.rs#L21)
- [module `shop-api::lpt3`](crate/shop-api/~6cpt3.md) · [`crates/shop-api/src/lib.rs:22`](../../crates/shop-api/src/lib.rs#L22)
- [module `shop-api::lpt4`](crate/shop-api/~6cpt4.md) · [`crates/shop-api/src/lib.rs:23`](../../crates/shop-api/src/lib.rs#L23)
- [module `shop-api::lpt5`](crate/shop-api/~6cpt5.md) · [`crates/shop-api/src/lib.rs:24`](../../crates/shop-api/src/lib.rs#L24)
- [module `shop-api::lpt6`](crate/shop-api/~6cpt6.md) · [`crates/shop-api/src/lib.rs:25`](../../crates/shop-api/src/lib.rs#L25)
- [module `shop-api::lpt7`](crate/shop-api/~6cpt7.md) · [`crates/shop-api/src/lib.rs:26`](../../crates/shop-api/src/lib.rs#L26)
- [module `shop-api::lpt8`](crate/shop-api/~6cpt8.md) · [`crates/shop-api/src/lib.rs:27`](../../crates/shop-api/src/lib.rs#L27)
- [module `shop-api::lpt9`](crate/shop-api/~6cpt9.md) · [`crates/shop-api/src/lib.rs:28`](../../crates/shop-api/src/lib.rs#L28)
- [module `shop-api::nul`](crate/shop-api/~6eul.md) · [`crates/shop-api/src/lib.rs:8`](../../crates/shop-api/src/lib.rs#L8)
- [module `shop-api::prn`](crate/shop-api/~70rn.md) · [`crates/shop-api/src/lib.rs:6`](../../crates/shop-api/src/lib.rs#L6)
- [module `shop-api::xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx`](crate/shop-api/xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx~~13f05a0b594787f5.md) · [`crates/shop-api/src/lib.rs:30`](../../crates/shop-api/src/lib.rs#L30)

## The top of the repository

The top of the repository has 11 parts and 0 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `shop-api`](crate/shop-api.md) · library · The API of the names example: modules whose names need an escape in a path. · uses 0, used by 0
- [crate `shop-cli`](crate/shop-cli.md) · library, binary · The library of the command-line tool. · uses 0, used by 0
- [crate `xtask@.`](crate/xtask@@root.md) · binary · The tasks of the names example. · uses 0, used by 0
- [crate `xtask@tools/my tools`](crate/xtask@tools-my~20tools.md) · binary · The tasks in a folder whose name has a space. · uses 0, used by 0
- [crate `xtask@tools/release`](crate/xtask@tools-release.md) · binary · The tasks of a release. · uses 0, used by 0
- [Go module `example.com/names`](go-module/@root.md) · Package names gives the names of the example. · uses 0, used by 0

### Row 2

- [Go module `tools-sync`](go-module/tools~2dsync.md) · Package toolssync is a module whose folder has a dash. · uses 0, used by 0
- [Go module `tools/sync`](go-module/tools-sync.md) · Package sync copies the names. · uses 0, used by 0

### Row 3

- [Durable Object `Cart@crates/shop-api`](data-store/durable-object-+c+art@crates-shop~2dapi.md) · Durable Object: binding `CARTS`, class name `Cart`. · uses 0, used by 0
- [Durable Object `Cart@shop-billing`](data-store/durable-object-+c+art@shop~2dbilling.md) · Durable Object: binding `CARTS`, class name `Cart`. · uses 0, used by 0
- [KV namespace `CACHE`](data-store/kv-+cache.md) · KV namespace: binding `CACHE`. · uses 0, used by 0
