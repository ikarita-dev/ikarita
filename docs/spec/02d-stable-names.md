---
type: Spec
title: "ikarita v0 spec — the stable names"
description: "Specifies the stable name of each part: the grammar, the crate key, the modules of a crate with several targets, the Go modules and packages, the data stores, and the error when two parts get the same stable name."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T14:05:58+09:00" }
---

This file is the fourth of five files on the model of ikarita v0. It
specifies the stable name of each part. [The parts](/spec/02a-parts.md)
specifies the tree of parts, the kinds and the other fields of a part. This file does not specify how a
reader finds a module or a data store (see the reader files).

# Stable names

Each part has a stable name made from its kind and its path in the code
(D34). Two points in time show the same part when the stable name is the
same. A renamed or moved part is one part removed and one part added (D34).
The stable name contains no name of the product.

## Grammar

From `0.1.0-alpha.7` the kinds `service` and `database` belong to the catalog join (`service:<id>`, `database:<id>`, [21a](/spec/21a-services-databases.md)), and `store-kind` also holds the jobs of a Wrangler file, `cron-trigger` and `queue-consumer`; `vercel-cron` has the same form with the route as label ([21c](/spec/21c-jobs.md), D281).

From `0.1.0-alpha.8` the kind `web-address` belongs to the address join (`web-address:<site>`, the site of a host in lowercase, [22a](/spec/22a-addresses.md), D306); no reader may declare it.

The kind `dir` is reserved: the page and the position name a folder box `dir:<folder>` ([The folder map](/spec/20a-folder-map.md), D251), so no reader declares it.

```text
stable-name   = crate-name / module-name / go-module-name / go-package-name / store-name / later-name
crate-name    = "crate:" crate-key
crate-key     = package-name [ "@" folder ]
module-name   = "module:" crate-key [ "~" target-name ] "::" segment *( "::" segment )
go-module-name  = "go-module:" folder
go-package-name = "go-package:" folder
store-name    = store-kind ":" label [ "@" qualifier ]
store-kind    = "d1" / "r2" / "kv" / "queue" / "durable-object"
qualifier     = folder / script-name
later-name    = kind ":" ( folder / file )
folder        = "." / relative-path
```

- `package-name` is the `name` of the `[package]` in `Cargo.toml`, as
  written (for example `shop-api`, not `shop_api`).
- `target-name` is the `name` of a Cargo `bin` target, as written. It is
  in a stable name only in the one case of rule 6 of "Crates with a
  library and binaries" below.
- `segment` is the name of one module in the `mod` line, with a leading
  `r#` removed. The name of the file does not count: a `#[path]` attribute
  does not change the stable name.
- `folder` is the path of a folder from the root of the repository, with
  `/` between the names. It has no `.` or `..` name, no `/` at the start or
  at the end. A `\` is a byte of a name (02a). The root folder of the
  repository is `.`.
- `later-name` is the form for each kind of a later reader: the kind, then
  the path of the folder or the file of the part (D218). `file` has the
  form of `folder`. The text after the first `:` is the **key** of the name.
  The key is a path, except for a crate, a module and a data store.
- `label`, `qualifier` and `script-name` of a data store are defined under
  "Data stores" below.
- The characters are kept as in the code or in the file system. The map
  data does not escape them. The interactive page encodes them for the
  position (see [The interactive page](/spec/12a-interactive-page.md)).
- Package names, target names and Rust identifiers cannot contain `:`,
  `@` or `~`, so these characters separate the pieces.
- The tool takes a stable name apart only for the path of a page
  ([The committed map](/spec/09a-committed-map.md)), for the name in a title
  and for the rows of the tree. Else it only compares two stable
  names for equality and sorts them. The parent and the kind of a part are
  separate fields.

| Kind | Stable name | Example |
| --- | --- | --- |
| crate | `crate:<crate key>` | `crate:shop-api`, `crate:xtask@tools/release` |
| module | `module:<crate key>::<module path>` | `module:shop-api::routes::orders` |
| module of a later target, when an earlier target has a different module with the same path | `module:<crate key>~<target>::<module path>` | `module:shop-cli~shop-migrate::plan` |
| binary of a crate with a library (D366): the form `later-name`, the key is the root file | `binary:<root file>` | `binary:src/main.rs`, `binary:src/bin/shop-migrate.rs` |
| Go module | `go-module:<folder of go.mod>` | `go-module:tools/sync`, `go-module:.` |
| Go package | `go-package:<folder of the package>` | `go-package:tools/sync/internal/supplier` |
| data store | `<kind>:<label>`, or `<kind>:<label>@<qualifier>` | `d1:shop-production`, `kv:CACHE@workers/a` |

## Crates with a library and binaries

The modules of a crate come from its targets. This rule gives their stable
names. [The Rust reader: modules](/spec/04b-rust-modules.md) applies it.

1. The targets that count are the library target and the `bin` targets
   (D35). Their order is: the library target, then the `bin` targets in
   byte order of `name`.
2. The **main target** is the library target. When the crate has no
   library target, it is the `bin` target whose root file is
   `src/main.rs`. Else it is the first `bin` target in byte order of
   `name`. A crate always has one main target.
3. A module path is counted from the root file of its target. The root
   file of a target is not a module. It belongs to the crate, except the
   root file of a `bin` target of a crate that also has a library target:
   it is the **binary part** `binary:<root file>` (kind `binary`, label
   the target name, parent the crate; D366). Two `bin` targets with one
   root file (Cargo only warns) give one binary part, of the first target
   in the order of rule 1. The name of
   a target is normally not in a stable name:
   `module:<crate key>::<module path>` (D130).
4. Inside one target, all `mod` items that give the same module path are
   one part (for example two `cfg` versions of one module). The part has
   the files of all of them.
5. Across targets, two modules with the same module path are the same part
   when they have at least one file in common (for example `src/cli.rs`,
   declared by `src/lib.rs` and by `src/main.rs`).
6. Across targets, when two modules have the same module path and no file
   in common, the module of the later target (in the order of rule 1)
   takes the crate key `<crate key>~<target name>`, and so does each
   module inside it: `module:shop-cli~shop-migrate::plan`. This is the
   only use of `~` (D130).
7. The parent of a module is the module that contains it, or the crate for
   a top module of a target.

Examples, for one crate `shop-cli`:

- `src/lib.rs` has `mod args;` and `src/main.rs` has `mod commands;`. The
  parts inside the crate are `module:shop-cli::args` and
  `module:shop-cli::commands`. No `~`.
- `src/lib.rs` and `src/main.rs` both have `mod cli;`, and both give the
  file `src/cli.rs`. That is one part, `module:shop-cli::cli`.
- `src/lib.rs` has `mod plan;` (the file `src/plan.rs`), and the `bin`
  target `shop-migrate` in `src/bin/shop-migrate.rs` has `mod plan;` (the
  file `src/bin/plan.rs`). The library gives `module:shop-cli::plan`, and
  the binary gives `module:shop-cli~shop-migrate::plan`.

## Two crates with the same package name

Cargo package names are unique inside one workspace, but one repository can
hold several workspaces and single crates.

- When two or more crates of the repository have the same package name,
  each of them takes the crate key `<package name>@<folder of its
  Cargo.toml>`, for example `crate:xtask@tools/release` and
  `crate:xtask@tools/docs`. Their modules take the same crate key.
- When the package name is unique in the repository, the crate key is the
  package name only.

The label of such a crate stays the package name.

## Go modules and Go packages

- The stable name of a Go module is the folder of its `go.mod`. A Go module
  in the root folder is `go-module:.`. A Go module and its Go packages are
  separate parts on two levels (D31).
- The stable name of a Go package is the folder of the package from the
  root of the repository. A folder holds at most one package of one Go
  module, so the folder is unique. Examples: the root package of the Go
  module `tools/sync` is `go-package:tools/sync`; the root package of a Go
  module in the root folder is `go-package:.`; the package `internal/api`
  of that Go module is `go-package:internal/api`.

## Data stores

- The stable name of a data store is `<kind>:<label>`, for example
  `d1:shop-production` (D34, D116). The label is the resource name in the
  Wrangler configuration: the database name, the bucket name, the queue
  name or the class name of a Durable Object. A KV namespace has no name
  there, so its label is its binding name (D116). A D1 database or an R2
  bucket whose entry has no name also takes the binding name.
- Two Workers that bind the same resource give one part (D116).
- The Wrangler reader gives a qualifier, `<kind>:<label>@<qualifier>`,
  when two different data stores of one kind have the same label: each of
  them, except a D1 database, an R2 bucket or a queue with a resource
  name, takes a qualifier. For example,
  two KV namespaces with the binding name `CACHE` in two Workers are
  `kv:CACHE@workers/a` and `kv:CACHE@workers/b`. The qualifier is a
  folder (with the form of `folder` above) or the `script_name` of a
  Durable Object.
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md) owns
  the rules: which entries are one data store, the label, and the
  qualifier.

## When two parts get the same stable name

The rules above make each stable name unique in normal code. A reader must
check that each stable name that it gives is unique. When two parts still
get the same stable name, the reader stops with the error
`SameStableName` ("two parts have the same stable name") and the places
of the two parts (see
[The reader boundary](/spec/03a-reader-boundary.md)). For a code part,
this is possible only with a folder name that contains `~` or `::`. For a
data store, it is possible only with a folder name that is equal to a
`script_name` (see
[The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D31 | Go modules and Go packages |
| D34 | Stable names; Grammar; Data stores |
| D35 | Crates with a library and binaries |
| D116 | Data stores |
| D130 | Crates with a library and binaries |
| D218 | Grammar |

# Related

- [The parts](/spec/02a-parts.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, manifests, crates and tags](/spec/04a-rust-reader.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The interactive page](/spec/12a-interactive-page.md)
