---
type: Part
title: "module ikarita::output"
description: "Standard output and standard error (10a): the result on standard output, each error, warning and note on standard error with the prefix `<name>: `, colour only where it is allowed, and the items of `warnings` of the JSON result."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::output`

# module `ikarita::output`

- Kind: module
- Code: [`src/output.rs`](../../../../src/output.rs)

## What it does

> Standard output and standard error (10a): the result on standard
> output, each error, warning and note on standard error with the prefix
> `<name>: `, colour only where it is allowed, and the items of
> `warnings` of the JSON result.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/output.rs:9`](../../../../src/output.rs#L9)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/output.rs:12`](../../../../src/output.rs#L12)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/output.rs:13`](../../../../src/output.rs#L13)
- [module `ikarita::shown`](shown.md) · approximate · `use` line · [`src/output.rs:14`](../../../../src/output.rs#L14)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line, path in the code · [`src/cli.rs:20`](../../../../src/cli.rs#L20)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 8 relations of parts inside · [`src/commands.rs:26`](../../../../src/commands.rs#L26)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 1 relation of a part inside · [`src/hook.rs:17`](../../../../src/hook.rs#L17)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 3 relations of parts inside · [`src/setup.rs:27`](../../../../src/setup.rs#L27)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli["module cli"]
  crate__ikarita__commands["module commands"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__output["module output"]:::this
  crate__ikarita__setup["module setup"]
  crate__ikarita__shown["module shown"]
  crate__ikarita__cli -.-> crate__ikarita__output
  crate__ikarita__commands -.-> crate__ikarita__output
  crate__ikarita__hook -.-> crate__ikarita__output
  crate__ikarita__output -.-> crate__ikarita_model
  crate__ikarita__output -.-> crate__ikarita__errors
  crate__ikarita__output -.-> crate__ikarita__messages
  crate__ikarita__output -.-> crate__ikarita__shown
  crate__ikarita__setup -.-> crate__ikarita__output
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
