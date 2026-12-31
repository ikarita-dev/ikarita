---
type: Part
title: "crate ikarita-reader-rust"
description: "The Rust reader: crates, modules, relations and patterns of a Rust repository."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-rust`

# crate `ikarita-reader-rust`

- Kind: crate
- Output: library
- Code: [`crates/reader-rust/src/lib.rs`](../../../crates/reader-rust/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The Rust reader: crates, modules, relations and patterns of a Rust repository.

The doc comment:

> The Rust reader: crates, modules, relations and patterns of a Rust repository.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 60 relations of parts inside · [`crates/reader-rust/Cargo.toml:11`](../../../crates/reader-rust/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:80`](../../../Cargo.toml#L80)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_rust("crate ikarita-reader-rust · library"):::this
  crate__ikarita --> crate__ikarita_reader_rust
  crate__ikarita_reader_rust --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 28 parts inside, 1 related part outside and 101 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::candidates`](ikarita-reader-rust/candidates.md) · The candidates (04a, step 1 of "How the reader finds its files"): each `Cargo.toml` outside a skipped path and outside a folder `tests`, `examples` or `benches`, sorted by the number of `/`, then in byte order. · uses 0, used by 0
- [module `ikarita-reader-rust::child`](ikarita-reader-rust/child.md) · The parse of the Rust reader in its parse child (04b, "The parse child"; 03e; D156, D163). · uses 5, used by 1
- [module `ikarita-reader-rust::comments`](ikarita-reader-rust/comments.md) · The comments of a Rust file (29a, D595), from its tokens, and of a TOML file, from its tree. · uses 3, used by 0
- [module `ikarita-reader-rust::entries`](ikarita-reader-rust/entries.md) · The fixed entries of what the Rust reader did not look for (04d): the entries of "a crate exists" and of "a crate uses X". · uses 11, used by 0

### Row 2

- [module `ikarita-reader-rust::patterns`](ikarita-reader-rust/patterns.md) · The entry-point patterns of the Rust reader (03c, 04d): each pattern is one small unit with its own example (D79). · uses 6, used by 5

### Row 3

- [module `ikarita-reader-rust::code`](ikarita-reader-rust/code.md) · What the relations need from the code of one scope (04c): the code of a file without the inline modules in it, or the body of one inline module. · uses 3, used by 9
- [module `ikarita-reader-rust::source`](ikarita-reader-rust/source.md) · The Rust files of a tree as the module walk needs them (04b): the `mod` items of each file, from `syn`, or from the token scan of a file with a syntax error. · uses 7, used by 8

### Row 4

- [module `ikarita-reader-rust::request`](ikarita-reader-rust/request.md) · The path of a request in a Rust app (33d): the routes of axum, and the steps from each handler to the functions, the templates, the scripts and the tables that it can reach. · uses 10, used by 3
- [module `ikarita-reader-rust::uses`](ikarita-reader-rust/uses.md) · The relations of the code (04c, "use lines and paths in Rust code" and "Binding names"): the crate names of each target, the alias table of each module, the resolution of each path, the binding names, and one fact for each from, to, fact and file, with the lowest line. · uses 10, used by 2

### Row 5

- [module `ikarita-reader-rust::dependencies`](ikarita-reader-rust/dependencies.md) · The Cargo dependencies (04c, "Cargo dependencies"): a normal dependency with a `path` that is the folder of a crate B gives one exact fact from A to B, with the lowest line of a key of B in a table of normal dependencies of the `Cargo.toml` of A. · uses 2, used by 3
- [module `ikarita-reader-rust::packages`](ikarita-reader-rust/packages.md) · The packages of the catalog that the crates declare and that their code uses, and the environment variables that the code reads (21a): the facts that the core joins with the catalog. · uses 5, used by 2
- [module `ikarita-reader-rust::parts`](ikarita-reader-rust/parts.md) · The parts of one crate (04a, "Crates"; 04b): the crate part, its module parts, and the files that no part of it owns. · uses 10, used by 4

### Row 6

- [module `ikarita-reader-rust::crates`](ikarita-reader-rust/crates.md) · The crates (04a, step 6 of "How the reader finds its files", "Crates", "The output", "Tags"): the packages of the kept workspaces that are candidates and have a library or a `bin` target. · uses 4, used by 7
- [module `ikarita-reader-rust::merge`](ikarita-reader-rust/merge.md) · The module parts of one crate from the occurrences of its targets (04b, "cfg conditions"; 02d, rules 4 to 7 of "Crates with a library and binaries"): one part for each module path inside a target; across targets, one part for a file in common, else the crate key with `~`. · uses 4, used by 2

### Row 7

- [module `ikarita-reader-rust::copies`](ikarita-reader-rust/copies.md) · The copies of published crates (04a, "Copies of published crates"): a `Cargo.toml` that `cargo package` wrote is not a candidate, no candidate inside its folder is searched, and no part owns the files of its folder. · uses 2, used by 1
- [module `ikarita-reader-rust::docs`](ikarita-reader-rust/docs.md) · One text from a set of doc attributes (04b, "Descriptions"): the lines of the values, the stars of a block comment, the common indent, and the blank lines at the start and the end. · uses 2, used by 2
- [module `ikarita-reader-rust::lookup`](ikarita-reader-rust/lookup.md) · The resolution of one path by its text (04c, "The resolution of one path"): the start (`crate`, `self`, `super`, a leading `::`, an alias, a module inside the module, a crate name, the root in edition 2015), then the deepest module that the text names and that exists (D132). · uses 3, used by 2
- [module `ikarita-reader-rust::scan`](ikarita-reader-rust/scan.md) · The token scan of a file with a syntax error (04b, "A file with a syntax error"): the `mod` items at the top level and inside the braces of a top-level `mod name { … }`, with the attributes directly before them. · uses 3, used by 1
- [module `ikarita-reader-rust::walk`](ikarita-reader-rust/walk.md) · The module tree of one target (04b, "The module tree" and "Test modules"): from its root file, by `mod` items, in source order. · uses 6, used by 4
- [module `ikarita-reader-rust::workspaces`](ikarita-reader-rust/workspaces.md) · Finds which crates and workspaces the repository has, from its Cargo.toml files alone and with no cargo. · uses 3, used by 2

### Row 8

- [module `ikarita-reader-rust::attrs`](ikarita-reader-rust/attrs.md) · The attributes that the reader reads (04a, 04b): a `cfg` condition that needs `test`, a test item, the `path` of a module, and the doc attributes of a description. · uses 0, used by 5
- [module `ikarita-reader-rust::guard`](ikarita-reader-rust/guard.md) · The limit of depth of a Rust file before the parse (04b, "A file that the reader does not parse"). · uses 0, used by 3
- [module `ikarita-reader-rust::kinds`](ikarita-reader-rust/kinds.md) · The kinds of the parts of the Rust reader (02a, D204): the role and the word of each. · uses 1, used by 2
- [module `ikarita-reader-rust::manifest`](ikarita-reader-rust/manifest.md) · The place of the Cargo description of a crate (04b, "Descriptions"): the line of the key `description` in `[package]`, or in `[workspace.package]` of the root `Cargo.toml` when the crate takes it from its workspace. · uses 1, used by 2
- [module `ikarita-reader-rust::module_ids`](ikarita-reader-rust/module_ids.md) · The module paths of one crate, each with one number: a path is its parent and one name, so a deeper path costs one step, not the length of the path. · uses 0, used by 6
- [module `ikarita-reader-rust::only_types`](ikarita-reader-rust/only_types.md) · The paths of a database library that ask it (33i). · uses 0, used by 1

### Row 9

- [module `ikarita-reader-rust::resolve`](ikarita-reader-rust/resolve.md) · The file of a `mod x;` item (04b, "The module tree"): the module folder of a file, the inline modules around the item, `#[path]`, and `x.rs` before `x/mod.rs`. · uses 0, used by 4
- [module `ikarita-reader-rust::stack`](ikarita-reader-rust/stack.md) · The size of the stack on which the Rust reader parses and walks the Rust files (04b, "A file that the reader does not parse"). · uses 0, used by 1
