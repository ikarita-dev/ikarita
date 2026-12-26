---
type: Part
title: "module ikarita-reader-js::blocks"
description: "The statements at the top of a file, each with the names that it gives and the names that it uses: one function of a file does not use what another one uses (33g, \"The addresses to check\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::blocks`

# module `ikarita-reader-js::blocks`

- Kind: module
- Code: [`crates/reader-js/src/blocks.rs`](../../../../crates/reader-js/src/blocks.rs)

## What it does

> The statements at the top of a file, each with the names that it gives and the names that it uses: one function of a file does not use what another one uses (33g, "The addresses to check").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::named`](named.md) · approximate · path in the code · [`crates/reader-js/src/blocks.rs:217`](../../../../crates/reader-js/src/blocks.rs#L217)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/blocks.rs:8`](../../../../crates/reader-js/src/blocks.rs#L8)

Indirect: 37 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:85`](../../../../crates/reader-js/src/parse.rs#L85)
- [module `ikarita-reader-js::reaches`](reaches.md) · approximate · `use` line · [`crates/reader-js/src/reaches.rs:7`](../../../../crates/reader-js/src/reaches.rs#L7)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:8`](../../../../crates/reader-js/src/request/steps/names.rs#L8)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/sign_in.rs:10`](../../../../crates/reader-js/src/sign_in.rs#L10)
- [module `ikarita-reader-js::taken`](taken.md) · approximate · path in the code · [`crates/reader-js/src/taken.rs:60`](../../../../crates/reader-js/src/taken.rs#L60)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]:::this
  crate__ikarita_reader_js__named["module named"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__reaches["module reaches"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__sign_Uin["module sign_in"]
  crate__ikarita_reader_js__taken["module taken"]
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__named
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__reaches -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__sign_Uin -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__taken -.-> crate__ikarita_reader_js__blocks
  classDef this stroke-width:3px
```
