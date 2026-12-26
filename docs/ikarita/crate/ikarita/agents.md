---
type: Part
title: "module ikarita::agents"
description: "The block of the tool in `AGENTS.md` (D340): the rules for any agent, between two marker lines, which `map` and the hook keep current."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::agents`

# module `ikarita::agents`

- Kind: module
- Code: [`src/agents.rs`](../../../../src/agents.rs)

## What it does

> The block of the tool in `AGENTS.md` (D340): the rules for any agent,
> between two marker lines, which `map` and the hook keep current. The
> tool never changes a line outside the markers. It also writes the
> block into `CLAUDE.md` when that file exists and does not import
> `AGENTS.md`; it never makes `CLAUDE.md`. Nothing in CI, with
> `--no-agents`, or with the variable `<NAME>_NO_AGENTS` set.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/agents.rs:17`](../../../../src/agents.rs#L17)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/agents.rs:22`](../../../../src/agents.rs#L22)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/agents.rs:24`](../../../../src/agents.rs#L24)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 1 relation of a part inside · [`src/agents.rs:25`](../../../../src/agents.rs#L25)
- [module `ikarita::version`](version.md) · approximate · 1 relation of a part inside · [`src/agents/block.rs:12`](../../../../src/agents/block.rs#L12)

Indirect: 39 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/map.rs:150`](../../../../src/commands/map.rs#L150)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/agents.rs:11`](../../../../src/hook/agents.rs#L11)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__agents["module agents"]:::this
  crate__ikarita__commands["module commands"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__output["module output"]
  crate__ikarita__setup["module setup"]
  crate__ikarita__version["module version"]
  crate__ikarita__agents -.-> crate__ikarita_model
  crate__ikarita__agents -.-> crate__ikarita__messages
  crate__ikarita__agents -.-> crate__ikarita__output
  crate__ikarita__agents -.-> crate__ikarita__setup
  crate__ikarita__agents -.-> crate__ikarita__version
  crate__ikarita__commands -.-> crate__ikarita__agents
  crate__ikarita__hook -.-> crate__ikarita__agents
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__version["module version"]:::outside
  subgraph crate__ikarita__agents ["module agents"]
    crate__ikarita__agents__block["module block"]
  end
  crate__ikarita__agents__block -.-> crate__ikarita_model
  crate__ikarita__agents__block -.-> crate__ikarita__version
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::agents::block`](agents/block.md) · The text of the block and its place in a file (D340). · uses 2, used by 0
