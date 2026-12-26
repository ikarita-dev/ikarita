---
type: Part
title: "module ikarita-reader-js::sign_in"
description: "The files that set up a sign-in library: they call its set-up function, or a function of a package of the repository that calls it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::sign_in`

# module `ikarita-reader-js::sign_in`

- Kind: module
- Code: [`crates/reader-js/src/sign_in.rs`](../../../../crates/reader-js/src/sign_in.rs)

## What it does

> The files that set up a sign-in library: they call its set-up function, or a function of a package of the repository that calls it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/sign_in.rs:5`](../../../../crates/reader-js/src/sign_in.rs#L5)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/sign_in.rs:9`](../../../../crates/reader-js/src/sign_in.rs#L9)
- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/sign_in.rs:10`](../../../../crates/reader-js/src/sign_in.rs#L10)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/sign_in.rs:11`](../../../../crates/reader-js/src/sign_in.rs#L11)
- [module `ikarita-reader-js::named`](named.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:12`](../../../../crates/reader-js/src/sign_in.rs#L12)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/sign_in.rs:13`](../../../../crates/reader-js/src/sign_in.rs#L13)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/sign_in.rs:14`](../../../../crates/reader-js/src/sign_in.rs#L14)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:15`](../../../../crates/reader-js/src/sign_in.rs#L15)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:16`](../../../../crates/reader-js/src/sign_in.rs#L16)

Indirect: 34 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · path in the code · [`crates/reader-js/src/facts.rs:238`](../../../../crates/reader-js/src/facts.rs#L238)
- [module `ikarita-reader-js::inner`](inner.md) · approximate · path in the code · [`crates/reader-js/src/inner.rs:199`](../../../../crates/reader-js/src/inner.rs#L199)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parse.rs:76`](../../../../crates/reader-js/src/parse.rs#L76)
- [module `ikarita-reader-js::request`](request.md) · approximate · path in the code, and 4 relations of parts inside · [`crates/reader-js/src/request.rs:65`](../../../../crates/reader-js/src/request.rs#L65)

Indirect: 25 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__request["module request"]:::outside
  subgraph crate__ikarita_reader_js__sign_Uin ["module sign_in"]
    crate__ikarita_reader_js__sign_Uin__adapter["module adapter"]
    crate__ikarita_reader_js__sign_Uin__fit["module fit"]
  end
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__sign_Uin__adapter
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__sign_Uin__adapter
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__sign_Uin__fit
  crate__ikarita_reader_js__sign_Uin__adapter -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__sign_Uin__adapter -.-> crate__ikarita_reader_js__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::sign_in::adapter`](sign_in/adapter.md) · The tables that the app gives to its sign-in library: the ones in the schema of its adapter (35c). · uses 2, used by 2
- [module `ikarita-reader-js::sign_in::fit`](sign_in/fit.md) · Which functions in the options of a sign-in library a call can run: `signInMagicLink` can run `sendMagicLink` (35c). · uses 0, used by 1
