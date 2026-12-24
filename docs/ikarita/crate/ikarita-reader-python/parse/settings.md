---
type: Part
title: "module ikarita-reader-python::parse::settings"
description: "Reads the settings of Django that the map needs, for example INSTALLED_APPS and STATICFILES_DIRS."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::settings`

# module `ikarita-reader-python::parse::settings`

- Kind: module
- Code: [`crates/reader-python/src/parse/settings.rs`](../../../../../crates/reader-python/src/parse/settings.rs)

## What it does

> Reads the settings of Django that the map needs, for example INSTALLED_APPS and STATICFILES_DIRS.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/settings.rs:4`](../../../../../crates/reader-python/src/parse/settings.rs#L4)
- [module `ikarita-reader-python::parse::path`](path.md) · approximate · `use` line · [`crates/reader-python/src/parse/settings.rs:5`](../../../../../crates/reader-python/src/parse/settings.rs#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-python/src/parse/walk.rs:235`](../../../../../crates/reader-python/src/parse/walk.rs#L235)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__path["module path"]
  crate__ikarita_reader_python__parse__settings["module settings"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__settings -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__settings -.-> crate__ikarita_reader_python__parse__path
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__settings
  classDef this stroke-width:3px
```
