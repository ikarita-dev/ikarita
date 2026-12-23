---
type: Part
title: "module ikarita-reader-php::parse::walk::classes"
description: "Takes the declaration of a PHP class, interface, trait or enum with the classes that it extends."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::walk`](../walk.md) › module `ikarita-reader-php::parse::walk::classes`

# module `ikarita-reader-php::parse::walk::classes`

- Kind: module
- Code: [`crates/reader-php/src/parse/walk/classes.rs`](../../../../../../crates/reader-php/src/parse/walk/classes.rs)

## What it does

> Takes the declaration of a PHP class, interface, trait or enum with the classes that it extends.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4319349.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::annotation`](../annotation.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk/classes.rs:3`](../../../../../../crates/reader-php/src/parse/walk/classes.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__annotation["module annotation"]:::outside
  crate__ikarita_reader_php__parse__walk__classes["module classes"]:::this
  crate__ikarita_reader_php__parse__walk__classes -.-> crate__ikarita_reader_php__parse__annotation
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
