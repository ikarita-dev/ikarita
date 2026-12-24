---
type: Part
title: "module ikarita-reader-python::apps"
description: "Finds the Python Apps of a repository from their manifests, manage.py and code with no manifest, and says which App owns a file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::apps`

# module `ikarita-reader-python::apps`

- Kind: module
- Code: [`crates/reader-python/src/apps.rs`](../../../../crates/reader-python/src/apps.rs)

## What it does

> Finds the Python Apps of a repository from their manifests, manage.py and code with no manifest, and says which App owns a file.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/apps.rs:3`](../../../../crates/reader-python/src/apps.rs#L3)
- [module `ikarita-reader-python::keep`](keep.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/apps.rs:5`](../../../../crates/reader-python/src/apps.rs#L5)
- [module `ikarita-reader-python::manifest`](manifest.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/apps.rs:6`](../../../../crates/reader-python/src/apps.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/apps.rs:7`](../../../../crates/reader-python/src/apps.rs#L7)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/apps.rs:8`](../../../../crates/reader-python/src/apps.rs#L8)

## Used by

- [module `ikarita-reader-python::databases`](databases.md) · approximate · `use` line · [`crates/reader-python/src/databases.rs:5`](../../../../crates/reader-python/src/databases.rs#L5)
- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-python/src/entry_points.rs:5`](../../../../crates/reader-python/src/entry_points.rs#L5)
- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/facts.rs:5`](../../../../crates/reader-python/src/facts.rs#L5)
- [module `ikarita-reader-python::keep`](keep.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/keep.rs:5`](../../../../crates/reader-python/src/keep.rs#L5)
- [module `ikarita-reader-python::lines`](lines.md) · approximate · `use` line · [`crates/reader-python/src/lines.rs:5`](../../../../crates/reader-python/src/lines.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line · [`crates/reader-python/src/look.rs:3`](../../../../crates/reader-python/src/look.rs#L3)
- [module `ikarita-reader-python::parts`](parts.md) · approximate · `use` line · [`crates/reader-python/src/parts.rs:8`](../../../../crates/reader-python/src/parts.rs#L8)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/resolve.rs:4`](../../../../crates/reader-python/src/resolve.rs#L4)
- [module `ikarita-reader-python::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/run.rs:5`](../../../../crates/reader-python/src/run.rs#L5)
- [module `ikarita-reader-python::services`](services.md) · approximate · `use` line · [`crates/reader-python/src/services.rs:7`](../../../../crates/reader-python/src/services.rs#L7)
- [module `ikarita-reader-python::statics`](statics.md) · approximate · `use` line · [`crates/reader-python/src/statics.rs:5`](../../../../crates/reader-python/src/statics.rs#L5)
- [module `ikarita-reader-python::words`](words.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/words.rs:5`](../../../../crates/reader-python/src/words.rs#L5)

Indirect: 4 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__keep["module keep"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_python__apps ["module apps"]
    crate__ikarita_reader_python__apps__signs["module signs"]
  end
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_model
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::apps::signs`](apps/signs.md) · Finds the Apps that no manifest shows: the Django projects, the folders of scripts and the programs beside another language; and the pyproject.toml files that are only data of a crate. · uses 4, used by 0
