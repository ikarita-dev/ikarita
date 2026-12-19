---
type: Part
title: "module ikarita-reader-ruby::yaml"
description: "A small reader of the YAML of the schedule files (27e, \"Jobs from declared schedules\"; D418, D470): `config/recurring.yml`, `config/schedule.yml` and `config/sidekiq.yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::yaml`

# module `ikarita-reader-ruby::yaml`

- Kind: module
- Code: [`crates/reader-ruby/src/yaml.rs`](../../../../crates/reader-ruby/src/yaml.rs)

## What it does

> A small reader of the YAML of the schedule files (27e, "Jobs from
> declared schedules"; D418, D470): `config/recurring.yml`,
> `config/schedule.yml` and `config/sidekiq.yml`. It reads block mappings
> of plain or quoted texts, with the line of each key. A block sequence,
> a block text (`|`, `>`) and a flow form that ends on its line
> (`args: [ 1000 ]`) are values that the reader does not need: they are
> `Other`. An anchor, an alias, a merge key, a tag, ERB (`<%`), a second
> document, a flow form over several lines, a text over several lines or
> a tab in the indentation make the file one that cannot be read. No YAML
> library (16d).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::child`](child.md) · approximate · path in the code · [`crates/reader-ruby/src/child.rs:66`](../../../../crates/reader-ruby/src/child.rs#L66)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:22`](../../../../crates/reader-ruby/src/jobs.rs#L22)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__jobs["module jobs"]
  crate__ikarita_reader_ruby__yaml["module yaml"]:::this
  crate__ikarita_reader_ruby__child -.-> crate__ikarita_reader_ruby__yaml
  crate__ikarita_reader_ruby__jobs -.-> crate__ikarita_reader_ruby__yaml
  classDef this stroke-width:3px
```
