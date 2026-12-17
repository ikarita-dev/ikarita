---
type: Part
title: "crate ikarita-reader-wrangler"
description: "The Wrangler reader: the data stores of a Wrangler file."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-wrangler`

# crate `ikarita-reader-wrangler`

- Kind: crate
- Output: library
- Code: [`crates/reader-wrangler/src/lib.rs`](../../../crates/reader-wrangler/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The Wrangler reader: the data stores of a Wrangler file.

The doc comment:

> The Wrangler reader: the data stores of a Wrangler file.
>
> It finds the Wrangler files itself (06a), parses each one into a tree
> of values with the line of each key (TOML with `toml_edit`, JSON and
> JSONC with the parser of the crate `jsonc`), reads the entries of each
> kind, and gives one part for each data store with its facts and its
> shared names (06b). It also gives each folder that a Worker serves
> (19d). It runs no command.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](ikarita-jsonc.md) · exact · Cargo dependency, `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-wrangler/Cargo.toml:11`](../../../crates/reader-wrangler/Cargo.toml#L11)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-wrangler/Cargo.toml:12`](../../../crates/reader-wrangler/Cargo.toml#L12)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:57`](../../../Cargo.toml#L57)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_jsonc("crate ikarita-jsonc · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_wrangler("crate ikarita-reader-wrangler · library"):::this
  crate__ikarita --> crate__ikarita_reader_wrangler
  crate__ikarita_reader_wrangler --> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This level has 8 parts inside, 2 related parts outside and 15 relations.

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_wrangler ["crate ikarita-reader-wrangler · library"]
    crate__ikarita_reader_wrangler__entry["module entry"]
    crate__ikarita_reader_wrangler__fields["module fields"]
    crate__ikarita_reader_wrangler__files["module files"]
    crate__ikarita_reader_wrangler__kinds["module kinds"]
    crate__ikarita_reader_wrangler__parts["module parts"]
    crate__ikarita_reader_wrangler__served["module served"]
    crate__ikarita_reader_wrangler__stores["module stores"]
    crate__ikarita_reader_wrangler__toml["module toml"]
  end
  crate__ikarita_reader_wrangler__entry -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__files
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__kinds
  crate__ikarita_reader_wrangler__parts -.-> crate__ikarita_reader_wrangler__stores
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler__served -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__stores -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__stores -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__toml -.-> crate__ikarita_jsonc
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-wrangler::fields`](ikarita-reader-wrangler/fields.md) · The keys that the reader reads in one Wrangler file (06a): the scopes, the entries of each list, the Worker names, the entries of `notLookedFor`, and the errors of a key with a wrong value. · uses 3, used by 0
- [module `ikarita-reader-wrangler::parts`](ikarita-reader-wrangler/parts.md) · The part of each data store (06b): the label, the stable name with its qualifier, `code`, the facts and the shared names. · uses 5, used by 0
- [module `ikarita-reader-wrangler::served`](ikarita-reader-wrangler/served.md) · The website that a Worker serves (19d, "The fact"; 06a): `main` and the served folder of each scope, with the place of the key of the folder. · uses 2, used by 0
- [module `ikarita-reader-wrangler::toml`](ikarita-reader-wrangler/toml.md) · The parse of `wrangler.toml` (06a, "The parse"): TOML 1.0 with `toml_edit`, in its form that keeps the span of each key and value. · uses 1, used by 0

### Row 2

- [module `ikarita-reader-wrangler::entry`](ikarita-reader-wrangler/entry.md) · The entries of a Wrangler file (06a, "The keys that the reader reads"): one item of one list of a kind, in one scope, and the lists with their fields. · uses 1, used by 3
- [module `ikarita-reader-wrangler::files`](ikarita-reader-wrangler/files.md) · How the reader finds its files (06a): the candidates, the skipped folders, and the one Wrangler file of each folder. · uses 0, used by 1
- [module `ikarita-reader-wrangler::kinds`](ikarita-reader-wrangler/kinds.md) · The kinds of the parts of the Wrangler reader (02a, D204): each data store, with the role data and its word. · uses 1, used by 1
- [module `ikarita-reader-wrangler::stores`](ikarita-reader-wrangler/stores.md) · Which entries are one data store (06b): the binding sets, their representatives, the identity of each entry, and the steps that put each entry in exactly one data store. · uses 2, used by 1
