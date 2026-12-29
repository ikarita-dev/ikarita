---
type: Part
title: "module ikarita-reader-python::manifest"
description: "Holds the facts of the manifest of a Python App: its name, its description, its packages and the folders where a module name starts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::manifest`

# module `ikarita-reader-python::manifest`

- Kind: module
- Code: [`crates/reader-python/src/manifest.rs`](../../../../crates/reader-python/src/manifest.rs)

## What it does

> Holds the facts of the manifest of a Python App: its name, its description, its packages and the folders where a module name starts.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/manifest.rs:1`](../../../../crates/reader-python/src/manifest.rs#L1)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/manifest.rs:2`](../../../../crates/reader-python/src/manifest.rs#L2)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/apps.rs:6`](../../../../crates/reader-python/src/apps.rs#L6)
- [module `ikarita-reader-python::databases`](databases.md) · approximate · `use` line · [`crates/reader-python/src/databases.rs:6`](../../../../crates/reader-python/src/databases.rs#L6)
- [module `ikarita-reader-python::describe`](describe.md) · approximate · `use` line · [`crates/reader-python/src/describe.rs:3`](../../../../crates/reader-python/src/describe.rs#L3)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/resolve/modules.rs:4`](../../../../crates/reader-python/src/resolve/modules.rs#L4)
- [module `ikarita-reader-python::run`](run.md) · approximate · `use` line · [`crates/reader-python/src/run.rs:7`](../../../../crates/reader-python/src/run.rs#L7)
- [module `ikarita-reader-python::services`](services.md) · approximate · `use` line · [`crates/reader-python/src/services.rs:12`](../../../../crates/reader-python/src/services.rs#L12)
- [module `ikarita-reader-python::words`](words.md) · approximate · `use` line · [`crates/reader-python/src/words.rs:6`](../../../../crates/reader-python/src/words.rs#L6)

Indirect: 19 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_python__manifest ["module manifest"]
    crate__ikarita_reader_python__manifest__text["module text"]
    crate__ikarita_reader_python__manifest__toml["module toml"]
  end
  crate__ikarita_reader_python__manifest__text -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__manifest__text -.-> crate__ikarita_reader_python__paths
  crate__ikarita_reader_python__manifest__toml -.-> crate__ikarita_reader_python__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::manifest::text`](manifest/text.md) · Reads requirements.txt, with the files that it names, and setup.cfg. · uses 2, used by 0
- [module `ikarita-reader-python::manifest::toml`](manifest/toml.md) · Reads pyproject.toml (the standard form, Poetry, uv, maturin) and Pipfile with the line of each package. · uses 1, used by 0
