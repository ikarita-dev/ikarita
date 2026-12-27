---
type: Part
title: "module ikarita-exec::child"
description: "The parse child, on the side of the tool (03e, \"The parse child\"; D156, D163): the tool starts itself as a child, sends it the requests of a reader one at a time, and reads each reply, with a time limit."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::child`

# module `ikarita-exec::child`

- Kind: module
- Code: [`crates/exec/src/child.rs`](../../../../crates/exec/src/child.rs)

## What it does

> The parse child, on the side of the tool (03e, "The parse child"; D156,
> D163): the tool starts itself as a child, sends it the requests of a
> reader one at a time, and reads each reply, with a time limit. A child
> that stops before its reply is started again one time for the same
> request. A child that ends after its work is started again for the
> next request, so that the system takes back its memory.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/exec/src/child.rs:17`](../../../../crates/exec/src/child.rs#L17)
- [module `ikarita-exec::call`](call.md) · approximate · `use` line · [`crates/exec/src/child.rs:22`](../../../../crates/exec/src/child.rs#L22)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:14`](../../../../crates/exec/src/language.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__call["module call"]
  crate__ikarita_exec__child["module child"]:::this
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__child -.-> crate__ikarita_model
  crate__ikarita_exec__child -.-> crate__ikarita_exec__call
  crate__ikarita_exec__language -.-> crate__ikarita_exec__child
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_exec__child ["module child"]
    crate__ikarita_exec__child__serve["module serve"]
  end
  crate__ikarita_exec__child__serve -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-exec::child::serve`](child/serve.md) · The parse child, on the side of the child (03e, "The parse child"): it limits its own memory where the system enforces it, writes its first line, serves the requests of one reader one at a time, and ends after the reply in which its work reaches `CHILD_WORK`. · uses 1, used by 0
