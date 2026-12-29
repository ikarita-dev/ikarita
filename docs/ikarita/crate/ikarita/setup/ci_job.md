---
type: Part
title: "module ikarita::setup::ci_job"
description: "The CI job file (11c, \"The CI job file\"): its exact text for a repository with and without a Go module, the choice of the `go.mod`, its writing at the first map, and the change of its line `<NAME>_VERSION` when the map gets a newer version."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::ci_job`

# module `ikarita::setup::ci_job`

- Kind: module
- Code: [`src/setup/ci_job.rs`](../../../../../src/setup/ci_job.rs)

## What it does

> The CI job file (11c, "The CI job file"): its exact text for a
> repository with and without a Go module, the choice of the `go.mod`,
> its writing at the first map, and the change of its line
> `<NAME>_VERSION` when the map gets a newer version.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/setup/ci_job.rs:11`](../../../../../src/setup/ci_job.rs#L11)
- [crate `ikarita-reader-go`](../../ikarita-reader-go.md) · approximate · `use` line · [`src/setup/ci_job.rs:12`](../../../../../src/setup/ci_job.rs#L12)
- [module `ikarita::guarded`](../guarded.md) · approximate · `use` line · [`src/setup/ci_job.rs:17`](../../../../../src/setup/ci_job.rs#L17)
- [module `ikarita::setup::comment_job`](comment_job.md) · approximate · `use` line, path in the code · [`src/setup/ci_job.rs:16`](../../../../../src/setup/ci_job.rs#L16)
- [module `ikarita::setup::safe_write`](safe_write.md) · approximate · `use` line · [`src/setup/ci_job.rs:14`](../../../../../src/setup/ci_job.rs#L14)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 3 relations of parts inside · [`src/commands/comment/turn_on.rs:12`](../../../../../src/commands/comment/turn_on.rs#L12)
- [module `ikarita::hook`](../hook.md) · approximate · 2 relations of parts inside · [`src/hook/job.rs:17`](../../../../../src/hook/job.rs#L17)
- [module `ikarita::setup::comment_job`](comment_job.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/setup/comment_job.rs:11`](../../../../../src/setup/comment_job.rs#L11)

Indirect: 8 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go("crate ikarita-reader-go · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__guarded["module guarded"]:::outside
  crate__ikarita__hook["module hook"]:::outside
  crate__ikarita__setup__ci_Ujob["module ci_job"]:::this
  crate__ikarita__setup__comment_Ujob["module comment_job"]
  crate__ikarita__setup__safe_Uwrite["module safe_write"]
  crate__ikarita__commands -.-> crate__ikarita__setup__ci_Ujob
  crate__ikarita__hook -.-> crate__ikarita__setup__ci_Ujob
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita_model
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita_reader_go
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita__guarded
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita__setup__comment_Ujob
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__setup__comment_Ujob -.-> crate__ikarita__setup__ci_Ujob
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__setup__comment_Ujob["module comment_job"]:::outside
  subgraph crate__ikarita__setup__ci_Ujob ["module ci_job"]
    crate__ikarita__setup__ci_Ujob__older["module older"]
  end
  crate__ikarita__setup__ci_Ujob__older -.-> crate__ikarita_model
  crate__ikarita__setup__comment_Ujob -.-> crate__ikarita__setup__ci_Ujob__older
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::setup::ci_job::older`](ci_job/older.md) · The older texts of the CI job file (D343): the text that each version of the tool from 0.1.0-alpha.2 to 0.1.0-alpha.8 wrote, and the text of 0.1.0-alpha.9 to 0.1.0-alpha.18, which is the text of now with another first line (D590). · uses 1, used by 1
