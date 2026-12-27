---
type: Part
title: "module ikarita::parse_child"
description: "The parse child of the tool (03e, \"The parse child\"; D156, D163): the binary turns it on with the path of its own executable, and the runner of `go` then starts the tool again as a child for the parse of the files of a language."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::parse_child`

# module `ikarita::parse_child`

- Kind: module
- Code: [`src/parse_child.rs`](../../../../src/parse_child.rs)

## What it does

> The parse child of the tool (03e, "The parse child"; D156, D163): the
> binary turns it on with the path of its own executable, and the
> runner of `go` then starts the tool again as a child for
> the parse of the files of a language. A library caller and the tests that
> call the library do not turn it on: each reader then parses in its own
> process, with the same code.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/parse_child.rs:13`](../../../../src/parse_child.rs#L13)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`src/parse_child.rs:14`](../../../../src/parse_child.rs#L14)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · `use` line · [`src/parse_child.rs:16`](../../../../src/parse_child.rs#L16)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/parse_child.rs:49`](../../../../src/parse_child.rs#L49)

Indirect: 48 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](binary-ikarita.md) · approximate · path in the code · [`src/main.rs:13`](../../../../src/main.rs#L13)
- [module `ikarita::commands`](commands.md) · approximate · path in the code, and 1 relation of a part inside · [`src/commands.rs:180`](../../../../src/commands.rs#L180)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · path in the code · [`src/comment_reader.rs:61`](../../../../src/comment_reader.rs#L61)
- [module `ikarita::replies`](replies.md) · approximate · path in the code · [`src/replies.rs:80`](../../../../src/replies.rs#L80)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__binary_ikarita["binary ikarita"]
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__comment_Ureader["module comment_reader"]
  crate__ikarita__parse_Uchild["module parse_child"]:::this
  crate__ikarita__readers["module readers"]
  crate__ikarita__replies["module replies"]
  crate__ikarita__binary_ikarita -.-> crate__ikarita__parse_Uchild
  crate__ikarita__commands -.-> crate__ikarita__parse_Uchild
  crate__ikarita__comment_Ureader -.-> crate__ikarita__parse_Uchild
  crate__ikarita__parse_Uchild -.-> crate__ikarita_exec
  crate__ikarita__parse_Uchild -.-> crate__ikarita_model
  crate__ikarita__parse_Uchild -.-> crate__ikarita__comment_Ureader
  crate__ikarita__parse_Uchild -.-> crate__ikarita__readers
  crate__ikarita__replies -.-> crate__ikarita__parse_Uchild
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
