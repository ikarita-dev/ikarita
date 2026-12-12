---
type: Spec
title: "ikarita v0 spec — adding a reader and the example repositories"
description: "Specifies how a contributor adds a reader after v0, and the example repositories that test each reader, each pattern and the core."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T07:45:56+09:00" }
---

This file specifies how a contributor adds a reader after v0, and the
example repositories: where they are, their form, how the tests compare
them, and the content of the two large examples. This file and
[The smaller examples](/spec/03d-small-examples.md) hold the complete list
of the example repositories of v0; a reader file names the examples that
it needs by the names of these two files. The boundary of a reader is in
[The reader boundary](/spec/03a-reader-boundary.md), and the patterns are
in [The patterns](/spec/03c-patterns.md). The model is in
[The parts](/spec/02a-parts.md),
[The content of a part](/spec/02b-part-content.md) and
[The stable names](/spec/02d-stable-names.md).

# Adding a reader after v0

A contributor adds a reader in these steps:

1. Write the reader as Rust code inside the tool, with the boundary of
   [The reader boundary](/spec/03a-reader-boundary.md). Give it a new
   identifier.
2. Add its kinds and the grammar of their stable names to the model. A new
   kind changes the map data, so `format` goes up by 1.
3. Add the reader to the fixed list of readers, after the readers of v0.
4. Add a reader file to the spec, with its patterns, its descriptions, its
   tags and its entries of `notLookedFor`.
5. Add example repositories for each part kind, each pattern and each
   error of the reader.
6. Run the tests. All examples, old and new, must pass.

What stays open after v0, with no design in v0:

- **A reader as an outside program.** The boundary is data: `Facts` has a
  JSON form with the field names of the reader boundary. A later tool can take the
  same facts from an outside program, through the same door as the costly
  extraction layer. It needs an answer for safety first, because the hook
  runs the tool at each commit (D75).
- **The costly extraction layer** (D25). rust-analyzer, rustdoc JSON or a
  call graph can later give more `UsesFact`s, with a new value of `fact`.
  A new value changes the map data, so `format` goes up by 1.
- **A pattern as data**, if patterns become many.

# The example repositories

Each reader comes with small example repositories and the expected map of
each. The tests compare them (D77). All examples are made up: no code, no
name and no text from a real project.

## The form of an example

Each example is a folder `testdata/examples/<name>/` at the root of the
repository of ikarita:

| Path | Content |
| --- | --- |
| `repo/` | The made-up repository, as plain files. |
| `expected/map.json` | The expected map data. |
| `expected/docs/ikarita/` | The expected committed map. |
| `expected/error.txt` | Only for an example that must stop: the exact message, and no `map.json`. |

The root `Cargo.toml` of ikarita excludes `testdata` from its workspace, so
that `cargo metadata` reads an example as a repository of its own.

## How the test compares

For each example, the test does these steps:

1. Make the `Tree`: the root is `repo/`, and the files are all regular
   files in it. The test uses no git.
2. Run the readers and the core, as `ikarita map` does.
3. Compare the map data with `expected/map.json`, byte for byte. Compare
   the set of files and the bytes of each file with `expected/docs/ikarita/`.
   For an error example, compare the message with `expected/error.txt`,
   and check that no map was made.
4. Run steps 2 and 3 a second time, and check the same bytes.
5. Check that no file in `repo/` changed.

When a comparison fails, the test names the example and the first file
that is different, and prints the different lines.

## How a contributor changes an expected map

A change of a reader or of the core can change an expected map on
purpose. Then the contributor:

1. Runs the tests with `IKARITA_UPDATE_EXAMPLES=1`. The tests write each
   result over its expected file, and pass.
2. Reads the change of each expected file with `git diff`, and checks that
   each change is intended.
3. Commits the expected files with the change of the code.

Only the tests read `IKARITA_UPDATE_EXAMPLES`. The tool never reads it.

## example-shop

**Purpose.** The small, complete example: each kind of v0 except the queue,
the KV namespace and the Durable Object, all three readers, a cross-reader
relation, and most patterns. The interactive page of v0 is accepted on this
example (D107). A second example, `example-shop-before`, is the same
repository at an earlier time; the core and the change view use the pair
(see [The core: the change](/spec/07c-core-change.md) and
[The change view](/spec/13-change-view.md)).

Level 1 of `example-shop` has 9 parts and 12 relations. The table gives
the machine values. The entry points and pages are those
of the part and of the parts inside it, by interface type.

| Stable name | Outputs | Tags | Entry points and pages |
| --- | --- | --- | --- |
| `crate:shop-api` | `worker` | `axum`, `rmcp`, `worker` | `rest`: `GET /products`, `POST /orders`, `GET /orders/{id}`, `POST /orders/{id}/refund`; `mcp`: `tool find_product`, `tool place_order`; `worker`: `fetch` |
| `crate:shop-admin` | `desktop-app` | `askama`, `tauri` | `desktop`: `command list_orders`, `command set_price`; pages: `pages/orders.html`, `pages/stock.html` |
| `crate:shop-cli` | `binary` | `clap` | `cli`: `shop export`, `shop import` |
| `crate:shop-core` | `library` | none | none |
| `crate:shop-notify` | `library` | none | none |
| `crate:shop-store` | `library` | `worker` | none |
| `go-module:tools/sync` | none | none | none |
| `d1:shop-production` | none | none | none |
| `r2:shop-files` | none | none | none |

- The parts inside: `shop-api` has the modules `routes`, `routes::orders`,
  `routes::products`, `routes::refunds`, `mcp`, `auth`, `state`, `error`.
  `shop-core` has `order`, `pricing`, `product`, `stock`, `money`.
  `shop-store` has `orders`, `products`, `files`, `migrate`. `tools/sync`
  has the Go packages `.`, `cmd/sync` (`binary`; `cli`: `sync`),
  `internal/supplier`, `internal/diff`, `internal/shopapi`. In all, 31 parts.
- The relations on level 1: the Cargo dependencies `shop-api` → `shop-core`,
  `shop-store`, `shop-notify`; `shop-admin` → `shop-core`, `shop-store`;
  `shop-cli` → `shop-core`, `shop-store`; `shop-store` → `shop-core`;
  `shop-notify` → `shop-core`; and the bindings `shop-store` →
  `d1:shop-production` (`DB`), `shop-store` → `r2:shop-files` (`FILES`),
  `shop-api` → `r2:shop-files` (`FILES`).
- 5 of 29 code parts have no description: `shop-notify`, `shop-api::state`,
  `shop-core::money`, `shop-store::migrate`, `internal/shopapi`.

It must cover these cases:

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
- a Go module with a root package, which gives its description (D112);
- `use` lines between modules and to other crates, and Go imports.

`example-shop-before` differs in this way: it has the crate
`shop-legacy-export` (output `binary`; `cli`: `legacy-export`, from the
clap root `#[command(name = "legacy-export")]`; a Cargo dependency on
`shop-store`); it has no `shop-notify` and no `shop-api::routes::refunds`;
the doc comments of `shop-core` and `shop-core::order` are older; and
`shop-core::pricing` has a different body.

## example-fleet

**Purpose.** The hard case: a level 1 with many parts and many relations,
to prove that the places and the views stay readable and that the tool
stays fast. Level 1 has 31 parts and 140 relations; the repository has 154
parts in all.

Level 1:

| Parts | Outputs |
| --- | --- |
| `fleet-api`, `fleet-dispatch`, `fleet-webhooks` | `worker` |
| `fleet-admin` | `desktop-app` |
| `fleet-cli`, `fleet-reports`, `fleet-simulator` | `binary` |
| `fleet-routing`, `fleet-tracking`, `fleet-billing`, `fleet-drivers`, `fleet-vehicles`, `fleet-orders`, `fleet-notifications`, `fleet-auth`, `fleet-domain`, `fleet-storage`, `fleet-events`, `fleet-geo`, `fleet-http-kit`, `fleet-telemetry`, `fleet-types`, `fleet-errors`, `fleet-config` | `library` |
| `go-module:tools/importer`, `go-module:tools/loadgen` | none |
| `d1:fleet-production` (`DB`), `d1:fleet-audit` (`AUDIT`), `r2:fleet-files` (`FILES`), `kv:CACHE`, `kv:SESSIONS` | none |

The 128 Cargo dependencies (each crate is written without `fleet-`):

| Crate | Uses |
| --- | --- |
| api | routing tracking billing drivers vehicles orders notifications auth http-kit telemetry config errors types |
| dispatch | routing tracking drivers vehicles orders events geo telemetry config errors types |
| webhooks | billing orders notifications auth http-kit events telemetry config errors |
| admin | drivers vehicles orders billing auth domain http-kit config types errors |
| cli | orders drivers vehicles storage config errors types telemetry |
| reports | billing orders tracking storage telemetry config types |
| simulator | routing tracking geo domain events config |
| routing | geo domain vehicles storage errors types |
| tracking | geo domain events storage telemetry errors types |
| billing | orders domain storage events errors types |
| drivers | domain storage auth errors types |
| vehicles | domain storage errors types |
| orders | domain storage events errors types |
| notifications | events domain http-kit config errors types |
| auth | domain storage config errors types |
| domain | types errors |
| storage | domain config errors types |
| events | domain types errors telemetry |
| geo | types errors |
| http-kit | errors telemetry config |
| telemetry | config types |
| errors | types |
| config | errors types |

The 12 bindings: api → `SESSIONS`, `FILES`; dispatch → `CACHE`; webhooks →
`CACHE`; reports → `FILES`; tracking → `CACHE`; auth → `SESSIONS`; billing
→ `AUDIT`; storage → `DB`, `AUDIT`, `FILES`; events → `AUDIT`.

The parts inside (a `*` marks a part with no description):

| Crate | Modules |
| --- | --- |
| api | routes handlers state auth |
| dispatch | routes handlers state auth* error jobs |
| webhooks | routes handlers state auth* error |
| admin | routes* handlers* state auth |
| cli | routes handlers state auth* error |
| reports | routes handlers state auth error |
| simulator* | routes handlers state auth |
| routing | model service rules store |
| tracking | model service rules store error* convert |
| billing | model service rules store error convert |
| drivers | model service rules store* error convert |
| vehicles | model service rules store error* |
| orders | model service rules store* |
| notifications | model* service rules store error |
| auth | model service* rules* store error* convert |
| domain | model* service rules store |
| storage | model* service* rules* store |
| events | model service rules store error |
| geo | model* service* rules store error convert* |
| http-kit | model service rules store error |
| telemetry* | model service rules store |
| types | model service* rules store error* |
| errors | model service rules store* error convert* |
| config | model service* rules* store* |

`tools/importer`* has the Go packages `cmd/importer` (binary),
`internal/parse`* and `internal/send`. `tools/loadgen`* has `cmd/loadgen`
(binary) and `internal/plan`*. Neither has a root package. So 33 of 149
code parts have no description.

It must cover these cases:

- three Wrangler files (in `fleet-api`, `fleet-dispatch` and
  `fleet-webhooks`), each of which binds the same five resources: `DB`
  (`fleet-production`), `AUDIT` (`fleet-audit`), `FILES` (`fleet-files`),
  and the KV namespaces `CACHE` and `SESSIONS`, with the same `id` in each
  file: each resource is one part;
- two KV namespaces, whose stable name is the binding name (D116);
- crates that write binding names (`reports` and the libraries
  `tracking`, `billing`, `auth`, `storage` and `events`); each has a
  normal dependency on `worker`, because the Rust reader reads binding
  names only in such a crate;
- each `use` line from a module to a different crate goes to a crate that
  is a Cargo dependency, so level 1 has exactly 140 relations;
- Go modules with no root package, so with no description (D112).

## Smaller examples

Each other case has its own small example: one for each case of a reader,
one for each pattern (D79) and one for each case of the places.
[The smaller examples](/spec/03d-small-examples.md) lists them, each with
what it proves.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D25, D75 | Adding a reader after v0 |
| D77 | The example repositories |
| D79 | Smaller examples (one for each pattern) |
| D107 | example-shop |
| D112 | example-shop; example-fleet |
| D116 | example-fleet (KV names) |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The patterns](/spec/03c-patterns.md)
- [The parts](/spec/02a-parts.md)
- [The stable names](/spec/02d-stable-names.md)
- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md)
- [The core: the change](/spec/07c-core-change.md)
- [The change view](/spec/13-change-view.md)
- [The repository of ikarita](/spec/16-repository.md)
