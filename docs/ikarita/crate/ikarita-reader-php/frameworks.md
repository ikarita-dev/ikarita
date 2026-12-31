---
type: Part
title: "module ikarita-reader-php::frameworks"
description: "The known folders of Laravel, Symfony and CakePHP with the word that a developer of the framework uses."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::frameworks`

# module `ikarita-reader-php::frameworks`

- Kind: module
- Code: [`crates/reader-php/src/frameworks.rs`](../../../../crates/reader-php/src/frameworks.rs)

## What it does

> The known folders of Laravel, Symfony and CakePHP with the word that a developer of the framework uses.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 131ce34. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/frameworks.rs:1`](../../../../crates/reader-php/src/frameworks.rs#L1)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/frameworks.rs:2`](../../../../crates/reader-php/src/frameworks.rs#L2)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parts`](parts.md) · approximate · `use` line · [`crates/reader-php/src/parts.rs:11`](../../../../crates/reader-php/src/parts.rs#L11)
- [module `ikarita-reader-php::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/stations.rs:9`](../../../../crates/reader-php/src/request/stations.rs#L9)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__frameworks["module frameworks"]:::this
  crate__ikarita_reader_php__parts["module parts"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__request["module request"]
  crate__ikarita_reader_php__frameworks -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__frameworks -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__parts -.-> crate__ikarita_reader_php__frameworks
  crate__ikarita_reader_php__request -.-> crate__ikarita_reader_php__frameworks
  classDef this stroke-width:3px
```
