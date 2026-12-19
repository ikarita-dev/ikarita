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

- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · 1 relation of a part inside · [`src/serve/top.rs:20`](../../../../src/serve/top.rs#L20)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 1 relation of a part inside · [`src/serve/top.rs:85`](../../../../src/serve/top.rs#L85)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:225`](../../../../src/serve/routes.rs#L225)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:108`](../../../../src/serve/routes.rs#L108)
- [module `ikarita::settings`](settings.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:12`](../../../../src/serve/routes.rs#L12)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:13`](../../../../src/serve/routes.rs#L13)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:14`](../../../../src/serve/routes.rs#L14)

Indirect: 31 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:16`](../../../../src/commands/open/served.rs#L16)

Indirect: 12 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 8 related parts outside and 10 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::serve::routes`](serve/routes.md) · The routes of the local server and its safety rules (23b, D348): the `Host`, the key, the `Origin`, `OPTIONS`, no path from the request. · uses 7, used by 1

### Row 2

- [module `ikarita::serve::http`](serve/http.md) · The HTTP/1.1 of the local server (23b, D348): one request on one connection, read with limits of size and time, and one answer with `Connection: close`. · uses 0, used by 1
- [module `ikarita::serve::top`](serve/top.md) · The top of a file for the preview of the template view (23b, "The top of a file"; D350): the first 12 lines, each cut at 200 characters, and the line of the first import. · uses 2, used by 1
