---
type: Part
title: "module ikarita-reader-js::sign_in::fit"
description: "Which functions in the options of a sign-in library a call can run: `signInMagicLink` can run `sendMagicLink` (35c)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::sign_in`](../sign_in.md) › module `ikarita-reader-js::sign_in::fit`

# module `ikarita-reader-js::sign_in::fit`

- Kind: module
- Code: [`crates/reader-js/src/sign_in/fit.rs`](../../../../../crates/reader-js/src/sign_in/fit.rs)

## What it does

> Which functions in the options of a sign-in library a call can run: `signInMagicLink` can run `sendMagicLink` (35c). The library decides it, so no answer is sure.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-js::request`](../request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/library.rs:15`](../../../../../crates/reader-js/src/request/steps/library.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__request["module request"]:::outside
  crate__ikarita_reader_js__sign_Uin__fit["module fit"]:::this
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__sign_Uin__fit
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
