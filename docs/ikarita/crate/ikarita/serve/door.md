---
type: Part
title: "module ikarita::serve::door"
description: "The address that opens the map (23c, D1022)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::door`

# module `ikarita::serve::door`

- Kind: module
- Code: [`src/serve/door.rs`](../../../../../src/serve/door.rs)

## What it does

> The address that opens the map (23c, D1022). The page holds the key of
> the server, and each account of the computer can ask `127.0.0.1`. So the
> page is at an address with a secret. The program that opens the browser
> gets another address, a ticket: other accounts can see the arguments of a
> program, and a ticket works one time.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/serve/door.rs:10`](../../../../../src/serve/door.rs#L10)
- [module `ikarita::serve::http`](http.md) · approximate · `use` line, path in the code · [`src/serve/door.rs:12`](../../../../../src/serve/door.rs#L12)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/door.rs:14`](../../../../../src/serve/door.rs#L14)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 2 relations of parts inside · [`src/commands/open/background.rs:18`](../../../../../src/commands/open/background.rs#L18)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line, path in the code · [`src/serve/routes.rs:9`](../../../../../src/serve/routes.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__serve__door["module door"]:::this
  crate__ikarita__serve__http["module http"]
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__commands -.-> crate__ikarita__serve__door
  crate__ikarita__serve__door -.-> crate__ikarita_model
  crate__ikarita__serve__door -.-> crate__ikarita__serve__http
  crate__ikarita__serve__door -.-> crate__ikarita__serve__routes
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__door
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
