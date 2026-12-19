---
type: Part
title: "module ikarita-model::catalog"
description: "The catalog of known packages (21b, D273 to D275): the one table that maps a package of npm, crates.io or Go modules, or the host of an address (22b, D303), to an outside service or a database engine."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::catalog`

# module `ikarita-model::catalog`

- Kind: module
- Code: [`crates/model/src/catalog.rs`](../../../../crates/model/src/catalog.rs)

## What it does

> The catalog of known packages (21b, D273 to D275): the one table that
> maps a package of npm, crates.io or Go modules, or the host of an
> address (22b, D303), to an outside service or a database engine. It is
> data, not code: three text files of this crate, parsed once at the
> first use. Each reader and the core use this table.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/catalog.rs:11`](../../../../crates/model/src/catalog.rs#L11)

## Used by

- [crate `ikarita-core`](../ikarita-core.md) · approximate · 2 relations of parts inside · [`crates/core/src/addresses.rs:10`](../../../../crates/core/src/addresses.rs#L10)
- [crate `ikarita-reader-go`](../ikarita-reader-go.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/packages.rs:10`](../../../../crates/reader-go/src/packages.rs#L10)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/packages.rs:9`](../../../../crates/reader-js/src/packages.rs#L9)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/services.rs:10`](../../../../crates/reader-ruby/src/services.rs#L10)
- [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/crates.rs:230`](../../../../crates/reader-rust/src/crates.rs#L230)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_reader_go("crate ikarita-reader-go · library"):::outside
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita_reader_rust("crate ikarita-reader-rust · library"):::outside
  crate__ikarita_model__catalog["module catalog"]:::this
  crate__ikarita_model__values["module values"]
  crate__ikarita_core -.-> crate__ikarita_model__catalog
  crate__ikarita_reader_go -.-> crate__ikarita_model__catalog
  crate__ikarita_reader_js -.-> crate__ikarita_model__catalog
  crate__ikarita_reader_ruby -.-> crate__ikarita_model__catalog
  crate__ikarita_reader_rust -.-> crate__ikarita_model__catalog
  crate__ikarita_model__catalog -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model__values["module values"]:::outside
  subgraph crate__ikarita_model__catalog ["module catalog"]
    crate__ikarita_model__catalog__check["module check"]
    crate__ikarita_model__catalog__hosts["module hosts"]
    crate__ikarita_model__catalog__prefix["module prefix"]
  end
  crate__ikarita_model__catalog__check -.-> crate__ikarita_model__values
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::catalog::check`](catalog/check.md) · The rules between the rows of the catalog (21b, 22b, "The tests"): a test of the crate runs them on the three files. · uses 1, used by 0
- [module `ikarita-model::catalog::hosts`](catalog/hosts.md) · The hosts of the catalog (22b, D303): `hosts.txt` maps the host of an address to the same targets as the packages, so that a package and an address of one service give one box. · uses 0, used by 0
- [module `ikarita-model::catalog::prefix`](catalog/prefix.md) · The prefixes of the names of the variables of a target (21a, 22b, "The longest prefix"). · uses 0, used by 0
