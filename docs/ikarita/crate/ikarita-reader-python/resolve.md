---
type: Part
title: "module ikarita-reader-python::resolve"
description: "Finds the files that an import reaches, and follows a name through the __init__.py files to the file that defines it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::resolve`

# module `ikarita-reader-python::resolve`

- Kind: module
- Code: [`crates/reader-python/src/resolve.rs`](../../../../crates/reader-python/src/resolve.rs)

## What it does

> Finds the files that an import reaches, and follows a name through the __init__.py files to the file that defines it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::apps`](apps.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/resolve.rs:4`](../../../../crates/reader-python/src/resolve.rs#L4)
- [module `ikarita-reader-python::manifest`](manifest.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/resolve/modules.rs:4`](../../../../crates/reader-python/src/resolve/modules.rs#L4)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/resolve.rs:5`](../../../../crates/reader-python/src/resolve.rs#L5)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/resolve.rs:6`](../../../../crates/reader-python/src/resolve.rs#L6)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::commands`](commands.md) · approximate · `use` line · [`crates/reader-python/src/commands.rs:9`](../../../../crates/reader-python/src/commands.rs#L9)
- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/facts.rs:17`](../../../../crates/reader-python/src/facts.rs#L17)
- [module `ikarita-reader-python::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-python/src/jobs.rs:13`](../../../../crates/reader-python/src/jobs.rs#L13)
- [module `ikarita-reader-python::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/lines.rs:10`](../../../../crates/reader-python/src/lines.rs#L10)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line · [`crates/reader-python/src/look.rs:5`](../../../../crates/reader-python/src/look.rs#L5)
- [module `ikarita-reader-python::reads`](reads.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/reads.rs:9`](../../../../crates/reader-python/src/reads.rs#L9)
- [module `ikarita-reader-python::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/code.rs:10`](../../../../crates/reader-python/src/request/code.rs#L10)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · 2 relations of parts inside · [`crates/reader-python/src/routes/django.rs:13`](../../../../crates/reader-python/src/routes/django.rs#L13)
- [module `ikarita-reader-python::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/run.rs:9`](../../../../crates/reader-python/src/run.rs#L9)
- [module `ikarita-reader-python::services`](services.md) · approximate · `use` line · [`crates/reader-python/src/services.rs:16`](../../../../crates/reader-python/src/services.rs#L16)
- [module `ikarita-reader-python::strings`](strings.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/strings.rs:6`](../../../../crates/reader-python/src/strings.rs#L6)

Indirect: 15 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__apps["module apps"]:::outside
  crate__ikarita_reader_python__manifest["module manifest"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_python__resolve ["module resolve"]
    crate__ikarita_reader_python__resolve__modules["module modules"]
  end
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__apps
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__manifest
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::resolve::modules`](resolve/modules.md) · Finds the file of a module name in the folders where Python looks for it. · uses 4, used by 0
