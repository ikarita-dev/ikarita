---
type: Spec
title: "ikarita v0 spec — the core: the join by a shared name"
description: "Specifies how the core joins a binding name that a reader gives in the code to the data stores that carry that name: the candidates, the top parts that run the code, the Wrangler folders, the scope, the relations, and the examples."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:53:32+09:00" }
---

This file specifies the third step of the core of
[The core: from the facts to the map data](/spec/07a-core-map.md): the
join by a shared name. The shapes of a `UsesFact` and of a shared name
are in [The reader boundary](/spec/03a-reader-boundary.md). Which entries
of a Wrangler file are one data store, and the shared names that it
carries, are in
[The Wrangler reader: data stores](/spec/06b-wrangler-stores.md).

A reader can give a relation to a part of a different reader. The core
joins the two by a name that they share (D78). In v0, the Rust reader gives
a binding name that the code writes, and the Wrangler reader gives the
binding names of each data store.

# Words of this file

- A **binding fact** is a `UsesFact` with `toName` (and `to: null`). Its
  `place` is in a file of the code.
- The **top part** of a part is the part of level 1 that contains it, or the
  part itself when it is on level 1: a crate or a Go module.
- The **folder of a top part** is its `folder` (the folder of its `Cargo.toml`
  or `go.mod`; `.` for the root folder).
- A **shared name** is an item of `sharedNames` of a part:
  `{ type, kind, name, place }`. Its **folder** is the folder of
  `place.path` (`.` for a file in the root folder). For a data store, that
  is the folder of a Wrangler file.
- A folder F is **at or above** a folder G when F is G, or F is `.`, or G
  starts with F followed by `/`.
- The **Cargo graph** is the set of `UsesFact`s with the fact
  `cargo-dependency`. Each goes from a crate to a crate. The fact
  `package-dependency` of a later reader counts in the same way (D217).

# The rule

For each binding fact X, with `from` = A and `toName` = N:

1. **Candidates.** The candidates are the shared names whose `type`,
   `kind` and `name` are equal to those of N, on any part. A candidate
   belongs to its part.
2. **No candidate.** When there is no candidate, X gives no relation. The
   core adds one entry to `notLookedFor`: the text `binding names with no
   data store in a Wrangler file`, and the place of X. Stop.
3. **The top parts that run the code.** Let U be the top part of A. The
   top parts that run the code of A are U, and each crate that uses U in
   the Cargo graph, directly or through other crates. Reason: the code of a library runs
   inside each program that includes it, with the bindings of that
   program (D136).
4. **The Wrangler files of each top part** (D361, from `0.1.0-alpha.11`).
   The **Worker of a Wrangler file** is the App of its `main`, by the
   function of the join of a job (D281): the part that owns the file of
   `main`, else the App above the folder of `main`; its top part. Each
   scope counts: the top level and each environment with its own `main`
   (the reader gives one `WorkerMainFact` for each, 03a). A file with no
   `main`, or whose `main` has no App above it, has **no Worker**. For
   each top part V of step 3:
   1. The Wrangler files of V are the files whose Worker is V.
   2. When V has none: the folder rule. Take the folders of the
      candidates of the files with no Worker that are at or above the
      folder of V. When there is one or more, the Wrangler folder of V is
      the deepest of them (the folder with the most names).
5. **The scope.** The scope is the candidates of the files of step 4.1
   and the candidates of the files with no Worker in the Wrangler folders
   of step 4.2, over all top parts. When it is empty, the scope is all
   candidates (D136). The relation stays exact (D45): `main` is data. A
   command (`build.command`), the `worker` dependency and "one Worker
   crate" connect no file (D362). **Known limit:** one file with two
   Workers (a different `main` in an environment) gives the candidates of
   the whole file to both.
6. **The relations.** Each part that has a candidate in the scope gives
   one fact with `from` = A, `to` = that part, `fact` = `binding`, the
   `place` of X, and the binding name `name` of N. Several candidates of
   one part give one fact. The merge puts the name in the item of `found`
   (`Found.name`).

So one binding fact can give several relations, and this is right: a
data store of the top level and a data store that an environment of the
same Worker uses (see
[The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)).

A binding fact never stops the tool. The join does not change the facts
of a data store.

# Examples

`example-shop`: the only Wrangler file is `crates/shop-api/wrangler.toml`.
It binds `DB` to `d1:shop-production` (at the top level and in
`env.staging`) and `FILES` to `r2:shop-files`.

| Binding fact | Top parts that run the code | Wrangler folders | Relation to |
| --- | --- | --- | --- |
| `module:shop-store::orders`, `d1` `DB` | `shop-store`, `shop-api`, `shop-admin`, `shop-cli` | `crates/shop-api` (of `shop-api`) | `d1:shop-production` (one fact, two candidates) |
| `module:shop-api::routes::products`, `r2` `FILES` | `shop-api` | `crates/shop-api` | `r2:shop-files` |

`example-fleet`: three Wrangler files, in the folders of `fleet-api`,
`fleet-dispatch` and `fleet-webhooks`, bind the same resources.

| Binding fact | Top parts that run the code | Wrangler folders | Relation to |
| --- | --- | --- | --- |
| `fleet-tracking`, `kv` `CACHE` | `tracking`, `api`, `dispatch`, `reports`, `simulator` | those of `api` and `dispatch` whose Wrangler file binds `CACHE` | `kv:CACHE` (one part; the same `id`) |
| `fleet-storage`, `d1` `DB` | `storage` and each crate that uses it, also through other crates | those of `api`, `dispatch`, `webhooks` | `d1:fleet-production` |
| `fleet-reports`, `r2` `FILES` | `reports` (no crate uses it) | none | all candidates: `r2:fleet-files` |

`mixed-binding-join`: the Workers `workers/a` and `workers/b` each have a
Wrangler file that binds `DB`, to `d1:db-a` and to `d1:db-b`. A library
`shared-a` is used only by `workers/a`.

| Binding fact | Relation to |
| --- | --- |
| code of `workers/a`, `DB` | `d1:db-a` only |
| code of `shared-a`, `DB` | `d1:db-a` only |
| code of a library that both Workers use, `DB` | `d1:db-a` and `d1:db-b` |
| code of a crate that no Worker uses, `DB` | `d1:db-a` and `d1:db-b` (all candidates) |
| code that writes `NOT_BOUND` | no relation; one entry `binding names with no data store in a Wrangler file` |

`wrangler-env-cross`: Worker A binds `DB` to `d1:db-a` at its top level,
and in `env.staging` to the database that Worker B declares at its top
level, `d1:db-b`. Both candidates of A are in the folder of A. So the code
of A that writes `DB` gives two relations: to `d1:db-a` and to `d1:db-b`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D78 | The whole file |
| D116 | Examples (one part for one resource) |
| D136 | The rule |

# The join of a served folder

The facts `served` of the Wrangler, the Go and the Rust reader are joined by folders, not by a
shared name. The rules are in "The join" of
[The website that a Worker serves](/spec/19d-served-website.md) (D225,
D234).

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The core: from the facts to the map data](/spec/07a-core-map.md)
