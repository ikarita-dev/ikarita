---
type: Part
title: "module ikarita-jsonc::yaml"
description: "A small reader of the YAML of the schedule files (27e, \"Jobs from declared schedules\"; D418, D470): `config/recurring.yml`, `config/schedule.yml` and `config/sidekiq.yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-jsonc`](../ikarita-jsonc.md) › module `ikarita-jsonc::yaml`

# module `ikarita-jsonc::yaml`

- Kind: module
- Code: [`crates/jsonc/src/yaml.rs`](../../../../crates/jsonc/src/yaml.rs)

## What it does

> A small reader of the YAML of the schedule files (27e, "Jobs from
> declared schedules"; D418, D470): `config/recurring.yml`,
> `config/schedule.yml` and `config/sidekiq.yml`. It reads block mappings
> of plain or quoted texts, with the line of each key, and the routes of
> Symfony (31e). A sequence of texts is a list, and a flow form that ends
> on its line (`[GET, HEAD]`, `{ path: /x }`) is read. A block text (`|`,
> `>`) and a sequence of other values are `Other`. An anchor, an alias, a merge key, a tag, ERB (`<%`), a second
> document, a flow form over several lines, a text over several lines or
> a tab in the indentation make the file one that cannot be read. No YAML
> library (16d).

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita-reader-php`](../ikarita-reader-php.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/routes/symfony.rs:3`](../../../../crates/reader-php/src/routes/symfony.rs#L3)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 2 relations of parts inside · [`crates/reader-ruby/src/child.rs:65`](../../../../crates/reader-ruby/src/child.rs#L65)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita_jsonc__yaml["module yaml"]:::this
  crate__ikarita_reader_php -.-> crate__ikarita_jsonc__yaml
  crate__ikarita_reader_ruby -.-> crate__ikarita_jsonc__yaml
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
