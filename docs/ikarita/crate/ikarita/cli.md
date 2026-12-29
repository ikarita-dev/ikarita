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

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line · [`src/cli.rs:12`](../../../../src/cli.rs#L12)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 7 relations of parts inside · [`src/cli.rs:13`](../../../../src/cli.rs#L13)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/cli/args.rs:14`](../../../../src/cli/args.rs#L14)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 12 relations of parts inside · [`src/cli.rs:19`](../../../../src/cli.rs#L19)
- [module `ikarita::defects`](defects.md) · approximate · `use` line · [`src/cli.rs:20`](../../../../src/cli.rs#L20)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, and 3 relations of parts inside · [`src/cli.rs:21`](../../../../src/cli.rs#L21)
- [module `ikarita::hook`](hook.md) · approximate · `use` line · [`src/cli.rs:22`](../../../../src/cli.rs#L22)
- [module `ikarita::merge_driver`](merge_driver.md) · approximate · `use` line · [`src/cli.rs:23`](../../../../src/cli.rs#L23)
- [module `ikarita::messages`](messages.md) · approximate · 3 relations of parts inside · [`src/cli/args.rs:9`](../../../../src/cli/args.rs#L9)
- [module `ikarita::output`](output.md) · approximate · `use` line, path in the code · [`src/cli.rs:24`](../../../../src/cli.rs#L24)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/cli/help/comment.rs:5`](../../../../src/cli/help/comment.rs#L5)

Indirect: 41 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](binary-ikarita.md) · approximate · path in the code · [`src/main.rs:32`](../../../../src/main.rs#L32)
- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/describe.rs:10`](../../../../src/commands/describe.rs#L10)

Indirect: 27 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 6 related parts outside and 13 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__sharing["module sharing"]:::outside
  subgraph crate__ikarita__cli ["module cli"]
    crate__ikarita__cli__args["module args"]
    crate__ikarita__cli__help["module help"]
    crate__ikarita__cli__listing["module listing"]
  end
  crate__ikarita__cli__args -.-> crate__ikarita_model
  crate__ikarita__cli__args -.-> crate__ikarita_share
  crate__ikarita__cli__args -.-> crate__ikarita__cli__listing
  crate__ikarita__cli__args -.-> crate__ikarita__errors
  crate__ikarita__cli__args -.-> crate__ikarita__messages
  crate__ikarita__cli__help -.-> crate__ikarita_model
  crate__ikarita__cli__help -.-> crate__ikarita__cli__args
  crate__ikarita__cli__help -.-> crate__ikarita__cli__listing
  crate__ikarita__cli__help -.-> crate__ikarita__sharing
  crate__ikarita__cli__listing -.-> crate__ikarita_model
  crate__ikarita__cli__listing -.-> crate__ikarita__cli__args
  crate__ikarita__commands -.-> crate__ikarita__cli__args
  crate__ikarita__commands -.-> crate__ikarita__cli__listing
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::cli::help`](cli/help.md) · The help texts (10a, 10b), exactly, with the name of the tool from its one definition and the version of the tool. · uses 4, used by 0

### Row 2

- [module `ikarita::cli::args`](cli/args.md) · The arguments of the tool (10a, "Options and usage errors", "Help and version"), with its own code, because the help texts and the usage errors are exact (16d). · uses 5, used by 3
- [module `ikarita::cli::listing`](cli/listing.md) · The commands of this version of the tool, in one place (10a, "Help and version"): the help of the tool lists them, the message of an unknown command names them, and the parse of the arguments knows them. · uses 2, used by 3
