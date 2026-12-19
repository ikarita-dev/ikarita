---
type: Part
title: "module ikarita-reader-js::listen"
description: "The ports of the programs (27c, \"Local addresses\", D441): a start script of a `package.json` with `--port N`, `--port=N`, `-p N` or `PORT=N` listens on port N."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::listen`

# module `ikarita-reader-js::listen`

- Kind: module
- Code: [`crates/reader-js/src/listen.rs`](../../../../crates/reader-js/src/listen.rs)

## What it does

> The ports of the programs (27c, "Local addresses", D441): a start
> script of a `package.json` with `--port N`, `--port=N`, `-p N` or
> `PORT=N` listens on port N.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · path in the code · [`crates/reader-js/src/facts.rs:130`](../../../../crates/reader-js/src/facts.rs#L130)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__listen["module listen"]:::this
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__listen
  classDef this stroke-width:3px
```
