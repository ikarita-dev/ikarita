---
type: Part
title: "module ikarita-reader-js::child"
description: "The parse of the reader in its parse child (19a, \"The limits\"; 03e; D163)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::child`

# module `ikarita-reader-js::child`

- Kind: module
- Code: [`crates/reader-js/src/child.rs`](../../../../crates/reader-js/src/child.rs)

## What it does

> The parse of the reader in its parse child (19a, "The limits"; 03e;
> D163). One request is one code file. The reply says that a limit
> refuses the file, that it is minified, or gives its facts. The reader
> sends the requests to the parse child of the runner, or with no child
> serves them itself, with the same code. A child that stops on a file
> loses only that file: it is refused.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:11`](../../../../crates/reader-js/src/child.rs#L11)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:14`](../../../../crates/reader-js/src/child.rs#L14)
- [module `ikarita-reader-js::stack`](stack.md) · approximate · `use` line · [`crates/reader-js/src/child.rs:15`](../../../../crates/reader-js/src/child.rs#L15)
- [module `ikarita-reader-js::tokens`](tokens.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:16`](../../../../crates/reader-js/src/child.rs#L16)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/facts.rs:13`](../../../../crates/reader-js/src/facts.rs#L13)
- [module `ikarita-reader-js::keep`](keep.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/keep.rs:11`](../../../../crates/reader-js/src/keep.rs#L11)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/packages.rs:13`](../../../../crates/reader-js/src/packages.rs#L13)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts.rs:12`](../../../../crates/reader-js/src/parts.rs#L12)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:11`](../../../../crates/reader-js/src/run.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__child["module child"]:::this
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__keep["module keep"]
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__run["module run"]
  crate__ikarita_reader_js__stack["module stack"]
  crate__ikarita_reader_js__tokens["module tokens"]
  crate__ikarita_reader_js__child -.-> crate__ikarita_model
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__stack
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__tokens
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__keep -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__run -.-> crate__ikarita_reader_js__child
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
