---
type: Part
title: "module ikarita-reader-js::named"
description: "The names that a file exports at its top (22c, \"The methods of a route\"): `export function GET`, `export async function GET`, `export const GET = …`, `export const { GET, POST } = …`, `export { handler as GET }`, `export { GET } from \"./x\"`, and the line of `export default`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::named`

# module `ikarita-reader-js::named`

- Kind: module
- Code: [`crates/reader-js/src/named.rs`](../../../../crates/reader-js/src/named.rs)

## What it does

> The names that a file exports at its top (22c, "The methods of a
> route"): `export function GET`, `export async function GET`, `export
> const GET = …`, `export const { GET, POST } = …`, `export { handler as
> GET }`, `export { GET } from "./x"`, and the line of `export default`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/named.rs:9`](../../../../crates/reader-js/src/named.rs#L9)

Indirect: 40 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/blocks.rs:279`](../../../../crates/reader-js/src/blocks.rs#L279)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:78`](../../../../crates/reader-js/src/parse.rs#L78)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:12`](../../../../crates/reader-js/src/sign_in.rs#L12)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__named["module named"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__sign_Uin["module sign_in"]
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__named
  crate__ikarita_reader_js__named -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__named
  crate__ikarita_reader_js__sign_Uin -.-> crate__ikarita_reader_js__named
  classDef this stroke-width:3px
```
