---
type: Part
title: "module ikarita::setup::comment_job"
description: "The CI job file of the comment (37a, 37b): `comment --on` writes it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::comment_job`

# module `ikarita::setup::comment_job`

- Kind: module
- Code: [`src/setup/comment_job.rs`](../../../../../src/setup/comment_job.rs)

## What it does

> The CI job file of the comment (37a, 37b): `comment --on` writes it. One
> job reads the code of the pull request and has no right to write; the
> other one has the token that writes, and it never sees the code (D1056).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/comment_job.rs:7`](../../../../../src/setup/comment_job.rs#L7)
- [module `ikarita::comment`](../comment.md) · approximate · `use` line · [`src/setup/comment_job.rs:10`](../../../../../src/setup/comment_job.rs#L10)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line · [`src/setup/comment_job.rs:9`](../../../../../src/setup/comment_job.rs#L9)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 2 relations of parts inside · [`src/commands/comment.rs:22`](../../../../../src/commands/comment.rs#L22)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line, path in the code · [`src/setup/ci_job.rs:16`](../../../../../src/setup/ci_job.rs#L16)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__comment["module comment"]:::outside
  crate__ikarita__setup__ci_Ujob["module ci_job"]
  crate__ikarita__setup__comment_Ujob["module comment_job"]:::this
  crate__ikarita__commands -.-> crate__ikarita__setup__comment_Ujob
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita__setup__comment_Ujob
  crate__ikarita__setup__comment_Ujob -.-> crate__ikarita_model
  crate__ikarita__setup__comment_Ujob -.-> crate__ikarita__comment
  crate__ikarita__setup__comment_Ujob -.-> crate__ikarita__setup__ci_Ujob
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
