---
type: Part
title: "module ikarita-reader-ruby::deps"
description: "The gems of the repository (27c, \"The gems of the repository\"): an exact `package-dependency` from an App to the App of a gem that its Gemfile names by `path:` or by name, or that its gemspec names."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::deps`

# module `ikarita-reader-ruby::deps`

- Kind: module
- Code: [`crates/reader-ruby/src/deps.rs`](../../../../crates/reader-ruby/src/deps.rs)

## What it does

> The gems of the repository (27c, "The gems of the repository"): an
> exact `package-dependency` from an App to the App of a gem that its
> Gemfile names by `path:` or by name, or that its gemspec names.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line · [`crates/reader-ruby/src/deps.rs:7`](../../../../crates/reader-ruby/src/deps.rs#L7)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/deps.rs:8`](../../../../crates/reader-ruby/src/deps.rs#L8)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line · [`crates/reader-ruby/src/run.rs:13`](../../../../crates/reader-ruby/src/run.rs#L13)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__apps["module apps"]
  crate__ikarita_reader_ruby__deps["module deps"]:::this
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__run["module run"]
  crate__ikarita_reader_ruby__deps -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__deps -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__run -.-> crate__ikarita_reader_ruby__deps
  classDef this stroke-width:3px
```
