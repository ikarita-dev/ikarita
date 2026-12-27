---
type: Part
title: "module ikarita-exec::child"
description: "The parse child, on the side of the tool (03e, \"The parse child\"; D156, D163): the tool starts itself as a child, sends it the requests of a reader ahead of the replies, and reads each reply, with a time limit."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::child`

# module `ikarita-exec::child`

- Kind: module
- Code: [`crates/exec/src/child.rs`](../../../../crates/exec/src/child.rs)

## What it does

> The parse child, on the side of the tool (03e, "The parse child"; D156,
> D163): the tool starts itself as a child, sends it the requests of a
> reader ahead of the replies, and reads each reply, with a time limit. A
> child that stops before a reply is started again one time for the same
> request. A child that ends after its work is started again for the
> next request, so that the system takes back its memory.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/exec/src/child.rs:18`](../../../../crates/exec/src/child.rs#L18)
- [module `ikarita-exec::call`](call.md) · approximate · `use` line · [`crates/exec/src/child.rs:21`](../../../../crates/exec/src/child.rs#L21)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-exec::background`](background.md) · approximate · `use` line · [`crates/exec/src/background.rs:14`](../../../../crates/exec/src/background.rs#L14)
- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/exec/src/language.rs:16`](../../../../crates/exec/src/language.rs#L16)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__background["module background"]
  crate__ikarita_exec__call["module call"]
  crate__ikarita_exec__child["module child"]:::this
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__background -.-> crate__ikarita_exec__child
  crate__ikarita_exec__child -.-> crate__ikarita_model
  crate__ikarita_exec__child -.-> crate__ikarita_exec__call
  crate__ikarita_exec__language -.-> crate__ikarita_exec__child
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__language["module language"]:::outside
  subgraph crate__ikarita_exec__child ["module child"]
    crate__ikarita_exec__child__kept["module kept"]
    crate__ikarita_exec__child__pipe["module pipe"]
    crate__ikarita_exec__child__pool["module pool"]
    crate__ikarita_exec__child__serve["module serve"]
  end
  crate__ikarita_exec__child__kept -.-> crate__ikarita_model
  crate__ikarita_exec__child__pipe -.-> crate__ikarita_model
  crate__ikarita_exec__child__pool -.-> crate__ikarita_model
  crate__ikarita_exec__child__pool -.-> crate__ikarita_exec__child__kept
  crate__ikarita_exec__child__serve -.-> crate__ikarita_model
  crate__ikarita_exec__language -.-> crate__ikarita_exec__child__kept
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-exec::child::pipe`](child/pipe.md) · The two pipes of a parse child (03e, "The messages"): the tool writes the next requests while the child works, so the child never waits, and neither side waits for the other with a full pipe. · uses 1, used by 0
- [module `ikarita-exec::child::pool`](child/pool.md) · The parse children of one reader (03e, "More than one child"; D1101): one child for a small repository, and more of them, up to the cores of the computer, when there is work for them. · uses 2, used by 0
- [module `ikarita-exec::child::serve`](child/serve.md) · The parse child, on the side of the child (03e, "The parse child"): it limits its own memory where the system enforces it, writes its first line, serves the requests of one reader one at a time, and ends after the reply in which its work reaches `CHILD_WORK`. · uses 1, used by 0

### Row 2

- [module `ikarita-exec::child::kept`](child/kept.md) · The replies that the tool keeps from one run to the next (03e, "The kept replies"; D1104), as the runner sees them: this crate writes no file. · uses 1, used by 2
