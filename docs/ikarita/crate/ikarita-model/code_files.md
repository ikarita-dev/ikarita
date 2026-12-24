---
type: Part
title: "module ikarita-model::code_files"
description: "Parses the code files of a reader in its parse child: the limits of a file, the reply for each file, and what a language must give."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::code_files`

# module `ikarita-model::code_files`

- Kind: module
- Code: [`crates/model/src/code_files.rs`](../../../../crates/model/src/code_files.rs)

## What it does

> Parses the code files of a reader in its parse child: the limits of a file, the reply for each file, and what a language must give. The readers of PHP and Python share it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 09b3bdb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/code_files.rs:8`](../../../../crates/model/src/code_files.rs#L8)
- [module `ikarita-model::parse_bound`](parse_bound.md) · approximate · 1 relation of a part inside · [`crates/model/src/code_files/files.rs:7`](../../../../crates/model/src/code_files/files.rs#L7)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/code_files.rs:9`](../../../../crates/model/src/code_files.rs#L9)
- [module `ikarita-model::tokens`](tokens.md) · approximate · `use` line, path in the code · [`crates/model/src/code_files.rs:10`](../../../../crates/model/src/code_files.rs#L10)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__code_Ufiles["module code_files"]:::this
  crate__ikarita_model__parse["module parse"]
  crate__ikarita_model__parse_Ubound["module parse_bound"]
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__tokens["module tokens"]
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__parse
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__parse_Ubound
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__runner
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__tokens
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_model__parse["module parse"]:::outside
  crate__ikarita_model__parse_Ubound["module parse_bound"]:::outside
  crate__ikarita_model__runner["module runner"]:::outside
  subgraph crate__ikarita_model__code_Ufiles ["module code_files"]
    crate__ikarita_model__code_Ufiles__files["module files"]
  end
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__parse
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__parse_Ubound
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__runner
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::code_files::files`](code_files/files.md) · Holds the code files of one run of a reader, each parsed one time, and sends many files in each request. · uses 3, used by 0
