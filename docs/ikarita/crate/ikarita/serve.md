---
type: Part
title: "module ikarita::serve"
description: "The local server of `open` and `template` in a terminal (23b; D347 to D350): only the standard library, `127.0.0.1` only, one request at a time on one thread, the page as one complete file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::serve`

# module `ikarita::serve`

- Kind: module
- Code: [`src/serve.rs`](../../../../src/serve.rs)

## What it does

> The local server of `open` and `template` in a terminal (23b; D347 to
> D350): only the standard library, `127.0.0.1` only, one request at a
> time on one thread, the page as one complete file. It stops with
> Ctrl+C, SIGTERM or SIGHUP, prints nothing more and exits 0.

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:224`](../../../../src/serve/routes.rs#L224)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:108`](../../../../src/serve/routes.rs#L108)
- [module `ikarita::settings`](settings.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:12`](../../../../src/serve/routes.rs#L12)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:13`](../../../../src/serve/routes.rs#L13)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:14`](../../../../src/serve/routes.rs#L14)

Indirect: 32 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:16`](../../../../src/commands/open/served.rs#L16)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__serve["module serve"]:::this
  crate__ikarita__settings["module settings"]
  crate__ikarita__sharing["module sharing"]
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__commands -.-> crate__ikarita__serve
  crate__ikarita__serve -.-> crate__ikarita_share
  crate__ikarita__serve -.-> crate__ikarita_view
  crate__ikarita__serve -.-> crate__ikarita__settings
  crate__ikarita__serve -.-> crate__ikarita__sharing
  crate__ikarita__serve -.-> crate__ikarita__snapshot
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 6 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__settings["module settings"]:::outside
  crate__ikarita__sharing["module sharing"]:::outside
  crate__ikarita__snapshot["module snapshot"]:::outside
  subgraph crate__ikarita__serve ["module serve"]
    crate__ikarita__serve__http["module http"]
    crate__ikarita__serve__routes["module routes"]
    crate__ikarita__serve__top["module top"]
  end
  crate__ikarita__commands -.-> crate__ikarita__serve__routes
  crate__ikarita__serve__routes -.-> crate__ikarita_share
  crate__ikarita__serve__routes -.-> crate__ikarita_view
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__http
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__top
  crate__ikarita__serve__routes -.-> crate__ikarita__settings
  crate__ikarita__serve__routes -.-> crate__ikarita__sharing
  crate__ikarita__serve__routes -.-> crate__ikarita__snapshot
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::serve::routes`](serve/routes.md) · The routes of the local server and its safety rules (23b, D348): the `Host`, the key, the `Origin`, `OPTIONS`, no path from the request. · uses 7, used by 1

### Row 2

- [module `ikarita::serve::http`](serve/http.md) · The HTTP/1.1 of the local server (23b, D348): one request on one connection, read with limits of size and time, and one answer with `Connection: close`. · uses 0, used by 1
- [module `ikarita::serve::top`](serve/top.md) · The top of a file for the preview of the template view (23b, "The top of a file"; D350): the first 12 lines, each cut at 200 characters, and the line of the first import. · uses 0, used by 1
