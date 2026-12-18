---
type: Part
title: "module ikarita::serve::routes"
description: "The routes of the local server and its safety rules (23b, D348): the `Host`, the key, the `Origin`, `OPTIONS`, no path from the request."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::routes`

# module `ikarita::serve::routes`

- Kind: module
- Code: [`src/serve/routes.rs`](../../../../../src/serve/routes.rs)

## What it does

> The routes of the local server and its safety rules (23b, D348): the
> `Host`, the key, the `Origin`, `OPTIONS`, no path from the request.

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:185`](../../../../../src/serve/routes.rs#L185)
- [module `ikarita::serve::http`](http.md) · approximate · `use` line, path in the code · [`src/serve/routes.rs:9`](../../../../../src/serve/routes.rs#L9)
- [module `ikarita::serve::top`](top.md) · approximate · `use` line · [`src/serve/routes.rs:10`](../../../../../src/serve/routes.rs#L10)
- [module `ikarita::settings`](../settings.md) · approximate · `use` line, path in the code · [`src/serve/routes.rs:11`](../../../../../src/serve/routes.rs#L11)
- [module `ikarita::sharing`](../sharing.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:12`](../../../../../src/serve/routes.rs#L12)

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/open/served.rs:15`](../../../../../src/commands/open/served.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__serve__http["module http"]
  crate__ikarita__serve__routes["module routes"]:::this
  crate__ikarita__serve__top["module top"]
  crate__ikarita__settings["module settings"]:::outside
  crate__ikarita__sharing["module sharing"]:::outside
  crate__ikarita__commands -.-> crate__ikarita__serve__routes
  crate__ikarita__serve__routes -.-> crate__ikarita_share
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__http
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__top
  crate__ikarita__serve__routes -.-> crate__ikarita__settings
  crate__ikarita__serve__routes -.-> crate__ikarita__sharing
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
