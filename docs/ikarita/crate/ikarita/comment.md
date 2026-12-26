---
type: Part
title: "module ikarita::comment"
description: "The comment of a pull request (37a): what a change touches, in Markdown, for a person who never installed the tool."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::comment`

# module `ikarita::comment`

- Kind: module
- Code: [`src/comment.rs`](../../../../src/comment.rs)

## What it does

> The comment of a pull request (37a): what a change touches, in Markdown, for a person who never installed the tool. It has only facts of the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 4 relations of parts inside · [`src/comment.rs:13`](../../../../src/comment.rs#L13)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 3 relations of parts inside · [`src/comment.rs:14`](../../../../src/comment.rs#L14)
- [module `ikarita::unread_json`](unread_json.md) · approximate · 2 relations of parts inside · [`src/comment/json.rs:8`](../../../../src/comment/json.rs#L8)

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/commands/comment.rs:11`](../../../../src/commands/comment.rs#L11)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/setup/comment_job.rs:10`](../../../../src/setup/comment_job.rs#L10)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__comment["module comment"]:::this
  crate__ikarita__setup["module setup"]
  crate__ikarita__unread_Ujson["module unread_json"]
  crate__ikarita__commands -.-> crate__ikarita__comment
  crate__ikarita__comment -.-> crate__ikarita_core
  crate__ikarita__comment -.-> crate__ikarita_model
  crate__ikarita__comment -.-> crate__ikarita__unread_Ujson
  crate__ikarita__setup -.-> crate__ikarita__comment
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 6 parts inside, 3 related parts outside and 18 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__unread_Ujson["module unread_json"]:::outside
  subgraph crate__ikarita__comment ["module comment"]
    crate__ikarita__comment__different["module different"]
    crate__ikarita__comment__escape["module escape"]
    crate__ikarita__comment__json["module json"]
    crate__ikarita__comment__lists["module lists"]
    crate__ikarita__comment__table["module table"]
    crate__ikarita__comment__text["module text"]
  end
  crate__ikarita__comment__different -.-> crate__ikarita_core
  crate__ikarita__comment__different -.-> crate__ikarita_model
  crate__ikarita__comment__different -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__different -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__different -.-> crate__ikarita__comment__text
  crate__ikarita__comment__json -.-> crate__ikarita_core
  crate__ikarita__comment__json -.-> crate__ikarita_model
  crate__ikarita__comment__json -.-> crate__ikarita__unread_Ujson
  crate__ikarita__comment__table -.-> crate__ikarita_core
  crate__ikarita__comment__table -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__table -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__text -.-> crate__ikarita_core
  crate__ikarita__comment__text -.-> crate__ikarita_model
  crate__ikarita__comment__text -.-> crate__ikarita__comment__different
  crate__ikarita__comment__text -.-> crate__ikarita__comment__escape
  crate__ikarita__comment__text -.-> crate__ikarita__comment__lists
  crate__ikarita__comment__text -.-> crate__ikarita__comment__table
  crate__ikarita__comment__text -.-> crate__ikarita__unread_Ujson
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::comment::different`](comment/different.md) · The new and the lost URLs, and what a URL does now that it did not do before (36b), in the words of the comment. · uses 5, used by 1
- [module `ikarita::comment::json`](comment/json.md) · The JSON of `comment --json` (37a): the same facts as the text, for a program that makes its own text. · uses 3, used by 0

### Row 2

- [module `ikarita::comment::text`](comment/text.md) · The Markdown of the comment, in its order (D1040): the first sentence, the changed parts, what is different, the URLs to check, and where it comes from. · uses 7, used by 1

### Row 3

- [module `ikarita::comment::escape`](comment/escape.md) · The words of a repository in Markdown (37a, "The text of the repository"): a name, a path, a URL or a description can have any sign, and another person chose it. · uses 0, used by 3
- [module `ikarita::comment::lists`](comment/lists.md) · The lists of the comment (D1045): the first rows are open, and the others are in a closed list with a limit. · uses 0, used by 3
- [module `ikarita::comment::table`](comment/table.md) · The table of the changed parts, the most used first (37a). · uses 3, used by 1
