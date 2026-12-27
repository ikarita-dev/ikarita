---
type: Part
title: "module ikarita::serve"
description: "The local server of `open` (23b, 23c; D347 to D350, D1021): only the standard library, `127.0.0.1` only, one thread for each connection, the page as one complete file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::serve`

# module `ikarita::serve`

- Kind: module
- Code: [`src/serve.rs`](../../../../src/serve.rs)

## What it does

> The local server of `open` (23b, 23c; D347 to
> D350, D1021): only the standard library, `127.0.0.1` only, one thread for each
> connection, the page as one complete file. It stops with
> Ctrl+C, SIGTERM or SIGHUP, prints nothing more and exits 0; one with no
> terminal also stops some time after the last page closed.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:9`](../../../../src/serve/describe.rs#L9)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:163`](../../../../src/serve/describe.rs#L163)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:10`](../../../../src/serve/describe.rs#L10)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · 4 relations of parts inside · [`src/serve/describe.rs:12`](../../../../src/serve/describe.rs#L12)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:268`](../../../../src/serve/routes.rs#L268)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:64`](../../../../src/serve/routes.rs#L64)
- [module `ikarita::description_file`](description_file.md) · approximate · 2 relations of parts inside · [`src/serve/describe.rs:17`](../../../../src/serve/describe.rs#L17)
- [module `ikarita::errors`](errors.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:18`](../../../../src/serve/describe.rs#L18)
- [module `ikarita::guarded`](guarded.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:19`](../../../../src/serve/describe.rs#L19)
- [module `ikarita::messages`](messages.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:20`](../../../../src/serve/describe.rs#L20)
- [module `ikarita::position`](position.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:14`](../../../../src/serve/routes.rs#L14)
- [module `ikarita::repository`](repository.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:21`](../../../../src/serve/describe.rs#L21)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:15`](../../../../src/serve/routes.rs#L15)
- [module `ikarita::shown`](shown.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:22`](../../../../src/serve/describe.rs#L22)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 2 relations of parts inside · [`src/serve/describe.rs:23`](../../../../src/serve/describe.rs#L23)
- [module `ikarita::snapshot_map`](snapshot_map.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:24`](../../../../src/serve/describe.rs#L24)

Indirect: 32 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 12 relations of parts inside · [`src/commands/open/background.rs:20`](../../../../src/commands/open/background.rs#L20)
- [module `ikarita::messages`](messages.md) · approximate · 1 relation of a part inside · [`src/messages/settings.rs:8`](../../../../src/messages/settings.rs#L8)

Indirect: 22 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 17 related parts outside and 38 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::serve::describe`](serve/describe.md) · Save and Commit of a description in the page (29c, D524, D525): `POST /description` writes one entry, `POST /commit` commits its one file. · uses 14, used by 2

### Row 2

- [module `ikarita::serve::routes`](serve/routes.md) · The routes of the local server and its safety rules (23b, D348): the `Host`, the key, the `Origin`, `OPTIONS`, no path from the request. · uses 12, used by 4

### Row 3

- [module `ikarita::serve::door`](serve/door.md) · The address that opens the map (23c, D1022). · uses 3, used by 2
- [module `ikarita::serve::http`](serve/http.md) · The HTTP/1.1 of the local server (23b, D348): one request on one connection, read with limits of size and time, and one answer with `Connection: close`. · uses 0, used by 4
- [module `ikarita::serve::read`](serve/read.md) · Gives the page the text of one file at the click of a person, so they can read a document or the code of a part in the map. · uses 3, used by 2
- [module `ikarita::serve::signs`](serve/signs.md) · The signs of life of the pages of the local server (23c): each open page asks for something at least one time in a minute. · uses 0, used by 3
