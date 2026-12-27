---
type: Part
title: "module ikarita::replies"
description: "The kept replies of the parse children (03e, \"The kept replies\"; D1104): a run parses only the files that changed since an earlier run."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::replies`

# module `ikarita::replies`

- Kind: module
- Code: [`src/replies.rs`](../../../../src/replies.rs)

## What it does

> The kept replies of the parse children (03e, "The kept replies"; D1104): a
> run parses only the files that changed since an earlier run. They are in
> the git folder, and only the same user can write one that counts (13a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, and 1 relation of a part inside · [`src/replies.rs:14`](../../../../src/replies.rs#L14)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/replies.rs:15`](../../../../src/replies.rs#L15)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/replies.rs:16`](../../../../src/replies.rs#L16)
- [module `ikarita::history`](history.md) · approximate · `use` line, path in the code · [`src/replies.rs:20`](../../../../src/replies.rs#L20)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/replies.rs:80`](../../../../src/replies.rs#L80)

Indirect: 47 more parts, through the parts above.

## Used by

- [module `ikarita::code_tree`](code_tree.md) · approximate · `use` line, path in the code · [`src/code_tree.rs:17`](../../../../src/code_tree.rs#L17)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · `use` line · [`src/comment_reader.rs:13`](../../../../src/comment_reader.rs#L13)
- [module `ikarita::history`](history.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/history.rs:40`](../../../../src/history.rs#L40)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__code_Utree["module code_tree"]
  crate__ikarita__comment_Ureader["module comment_reader"]
  crate__ikarita__history["module history"]
  crate__ikarita__parse_Uchild["module parse_child"]
  crate__ikarita__replies["module replies"]:::this
  crate__ikarita__code_Utree -.-> crate__ikarita__replies
  crate__ikarita__comment_Ureader -.-> crate__ikarita__replies
  crate__ikarita__history -.-> crate__ikarita__replies
  crate__ikarita__replies -.-> crate__ikarita_exec
  crate__ikarita__replies -.-> crate__ikarita_git
  crate__ikarita__replies -.-> crate__ikarita_model
  crate__ikarita__replies -.-> crate__ikarita__history
  crate__ikarita__replies -.-> crate__ikarita__parse_Uchild
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  subgraph crate__ikarita__replies ["module replies"]
    crate__ikarita__replies__shard["module shard"]
  end
  crate__ikarita__replies__shard -.-> crate__ikarita_exec
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::replies::shard`](replies/shard.md) · One file of kept replies: a list of entries, compressed. · uses 1, used by 0
