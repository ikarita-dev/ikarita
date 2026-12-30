---
type: Part
title: "module ikarita::unread_json"
description: "Gives the page the files that a map could not read, with their line, so the person knows what is missing and why."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::unread_json`

# module `ikarita::unread_json`

- Kind: module
- Code: [`src/unread_json.rs`](../../../../src/unread_json.rs)

## What it does

The description file:

> Gives the page the files that a map could not read, with their line, so the person knows what is missing and why.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 9625c8f. The code changed after this text.

The doc comment:

> What the page says about the files that a map could not read (12a, "The
> note"; D1013). The words are made here, because the script of the page has a
> limit. They have the path and the line. The reason can have words of the
> file, so it stays in the terminal.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/unread_json.rs:6`](../../../../src/unread_json.rs#L6)

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/open/differs.rs:15`](../../../../src/commands/open/differs.rs#L15)
- [module `ikarita::comment`](comment.md) · approximate · 2 relations of parts inside · [`src/comment/json.rs:8`](../../../../src/comment/json.rs#L8)
- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:31`](../../../../src/snapshot.rs#L31)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__comment["module comment"]
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__unread_Ujson["module unread_json"]:::this
  crate__ikarita__commands -.-> crate__ikarita__unread_Ujson
  crate__ikarita__comment -.-> crate__ikarita__unread_Ujson
  crate__ikarita__snapshot -.-> crate__ikarita__unread_Ujson
  crate__ikarita__unread_Ujson -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
