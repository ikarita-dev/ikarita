---
type: Part
title: "crate ikarita-reader-php"
description: "The PHP reader: the Laravel, Symfony and CakePHP apps, the Composer packages and the PHP websites of a repository, their folders and files, and the class names between them."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-php`

# crate `ikarita-reader-php`

- Kind: crate
- Output: library
- Code: [`crates/reader-php/src/lib.rs`](../../../crates/reader-php/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The PHP reader: the Laravel, Symfony and CakePHP apps, the Composer packages and the PHP websites of a repository, their folders and files, and the class names between them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](ikarita-jsonc.md) · exact · Cargo dependency · [`crates/reader-php/Cargo.toml:11`](../../../crates/reader-php/Cargo.toml#L11)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-php/Cargo.toml:12`](../../../crates/reader-php/Cargo.toml#L12)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:83`](../../../Cargo.toml#L83)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_jsonc("crate ikarita-jsonc · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::this
  crate__ikarita --> crate__ikarita_reader_php
  crate__ikarita_reader_php --> crate__ikarita_jsonc
  crate__ikarita_reader_php --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 1 related part outside and 6 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_php ["crate ikarita-reader-php · library"]
    crate__ikarita_reader_php__child["module child"]
    crate__ikarita_reader_php__comments["module comments"]
    crate__ikarita_reader_php__kinds["module kinds"]
    crate__ikarita_reader_php__parse["module parse"]
    crate__ikarita_reader_php__paths["module paths"]
    crate__ikarita_reader_php__stack["module stack"]
  end
  crate__ikarita_reader_php__child -.-> crate__ikarita_model
  crate__ikarita_reader_php__child -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__child -.-> crate__ikarita_reader_php__stack
  crate__ikarita_reader_php__comments -.-> crate__ikarita_model
  crate__ikarita_reader_php__comments -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__kinds -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::child`](ikarita-reader-php/child.md) · Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map. · uses 3, used by 0
- [module `ikarita-reader-php::comments`](ikarita-reader-php/comments.md) · Finds the comments of a PHP file for the hash of its code; attributes, HTML and the annotations that a tool reads stay code. · uses 2, used by 0
- [module `ikarita-reader-php::kinds`](ikarita-reader-php/kinds.md) · Names the kinds of part of the PHP reader: an App, a folder and a file. · uses 1, used by 0
- [module `ikarita-reader-php::paths`](ikarita-reader-php/paths.md) · The path helpers of the PHP reader: the folder and the name of a file, a path from a folder, and which files are PHP code. · uses 0, used by 0

### Row 2

- [module `ikarita-reader-php::parse`](ikarita-reader-php/parse.md) · Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines. · uses 0, used by 2
- [module `ikarita-reader-php::stack`](ikarita-reader-php/stack.md) · The size of the stack for the parse of PHP files. · uses 0, used by 1
