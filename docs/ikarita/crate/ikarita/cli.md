---
type: Part
title: "module ikarita::cli"
description: "The run of the tool (10a): the arguments, the help and the version, the command, its exit code, and the error on both streams."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::cli`

# module `ikarita::cli`

- Kind: module
- Code: [`src/cli.rs`](../../../../src/cli.rs)

## What it does

> The run of the tool (10a): the arguments, the help and the version,
> the command, its exit code, and the error on both streams.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/cli.rs:11`](../../../../src/cli.rs#L11)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 2 relations of parts inside · [`src/cli.rs:13`](../../../../src/cli.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, and 1 relation of a part inside · [`src/cli.rs:14`](../../../../src/cli.rs#L14)
- [module `ikarita::messages`](messages.md) · approximate · 1 relation of a part inside · [`src/cli/args.rs:7`](../../../../src/cli/args.rs#L7)
- [module `ikarita::output`](output.md) · approximate · `use` line, path in the code · [`src/cli.rs:15`](../../../../src/cli.rs#L15)

Indirect: 9 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli["module cli"]:::this
  crate__ikarita__commands["module commands"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__output["module output"]
  crate__ikarita__cli -.-> crate__ikarita_model
  crate__ikarita__cli -.-> crate__ikarita__commands
  crate__ikarita__cli -.-> crate__ikarita__errors
  crate__ikarita__cli -.-> crate__ikarita__messages
  crate__ikarita__cli -.-> crate__ikarita__output
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  subgraph crate__ikarita__cli ["module cli"]
    crate__ikarita__cli__args["module args"]
    crate__ikarita__cli__help["module help"]
  end
  crate__ikarita__cli__args -.-> crate__ikarita__errors
  crate__ikarita__cli__args -.-> crate__ikarita__messages
  crate__ikarita__cli__help -.-> crate__ikarita_model
  crate__ikarita__cli__help -.-> crate__ikarita__cli__args
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::cli::help`](cli/help.md) · The help texts (10a, 10b), exactly, with the name of the tool from its one definition and the version of the tool. · uses 2, used by 0

### Row 2

- [module `ikarita::cli::args`](cli/args.md) · The arguments of the tool (10a, "Options and usage errors", "Help and version"), with its own code, because the help texts and the usage errors are exact (16d). · uses 2, used by 1
