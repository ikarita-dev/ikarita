---
type: Part
title: "module ikarita-reader-php::jobs::laravel"
description: "Reads one schedule of Laravel: what it runs, its time as the code writes it, and its environments."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::jobs`](../jobs.md) › module `ikarita-reader-php::jobs::laravel`

# module `ikarita-reader-php::jobs::laravel`

- Kind: module
- Code: [`crates/reader-php/src/jobs/laravel.rs`](../../../../../crates/reader-php/src/jobs/laravel.rs)

## What it does

> Reads one schedule of Laravel: what it runs, its time as the code writes it, and its environments.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/jobs/laravel.rs:1`](../../../../../crates/reader-php/src/jobs/laravel.rs#L1)
- [module `ikarita-reader-php::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-php/src/jobs/laravel.rs:4`](../../../../../crates/reader-php/src/jobs/laravel.rs#L4)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/jobs/laravel.rs:5`](../../../../../crates/reader-php/src/jobs/laravel.rs#L5)

## Used by

- [module `ikarita-reader-php::parse`](../parse.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/chain.rs:6`](../../../../../crates/reader-php/src/parse/eval/chain.rs#L6)
- [module `ikarita-reader-php::routes`](../routes.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/laravel.rs:10`](../../../../../crates/reader-php/src/routes/laravel.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__jobs__laravel["module laravel"]:::this
  crate__ikarita_reader_php__kinds["module kinds"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes["module routes"]:::outside
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_model
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_reader_php__kinds
  crate__ikarita_reader_php__jobs__laravel -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__parse -.-> crate__ikarita_reader_php__jobs__laravel
  crate__ikarita_reader_php__routes -.-> crate__ikarita_reader_php__jobs__laravel
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
