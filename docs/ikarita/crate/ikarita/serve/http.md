---
type: Part
title: "module ikarita::serve::http"
description: "The HTTP/1.1 of the local server (23b, D348): one request on one connection, read with limits of size and time, and one answer with `Connection: close`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::http`

# module `ikarita::serve::http`

- Kind: module
- Code: [`src/serve/http.rs`](../../../../../src/serve/http.rs)

## What it does

> The HTTP/1.1 of the local server (23b, D348): one request on one
> connection, read with limits of size and time, and one answer with
> `Connection: close`. No keep-alive, no chunked body.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::serve::describe`](describe.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:15`](../../../../../src/serve/describe.rs#L15)
- [module `ikarita::serve::door`](door.md) · approximate · `use` line, path in the code · [`src/serve/door.rs:12`](../../../../../src/serve/door.rs#L12)
- [module `ikarita::serve::read`](read.md) · approximate · `use` line, path in the code · [`src/serve/read.rs:25`](../../../../../src/serve/read.rs#L25)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line, path in the code · [`src/serve/routes.rs:10`](../../../../../src/serve/routes.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__serve__describe["module describe"]
  crate__ikarita__serve__door["module door"]
  crate__ikarita__serve__http["module http"]:::this
  crate__ikarita__serve__read["module read"]
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__serve__describe -.-> crate__ikarita__serve__http
  crate__ikarita__serve__door -.-> crate__ikarita__serve__http
  crate__ikarita__serve__read -.-> crate__ikarita__serve__http
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__http
  classDef this stroke-width:3px
```
