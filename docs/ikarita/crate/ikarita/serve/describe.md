---
type: Part
title: "module ikarita::serve::describe"
description: "Save and Commit of a description in the page (29c, D524, D525): `POST /description` writes one entry, `POST /commit` commits its one file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::describe`

# module `ikarita::serve::describe`

- Kind: module
- Code: [`src/serve/describe.rs`](../../../../../src/serve/describe.rs)

## What it does

> Save and Commit of a description in the page (29c, D524, D525): `POST /description` writes one entry, `POST /commit` commits its one file. The page sends a stable name; the server finds the file (23b, rule 5).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/serve/describe.rs:9`](../../../../../src/serve/describe.rs#L9)
- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · path in the code · [`src/serve/describe.rs:163`](../../../../../src/serve/describe.rs#L163)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:10`](../../../../../src/serve/describe.rs#L10)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:12`](../../../../../src/serve/describe.rs#L12)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:17`](../../../../../src/serve/describe.rs#L17)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/serve/describe.rs:18`](../../../../../src/serve/describe.rs#L18)
- [module `ikarita::guarded`](../guarded.md) · approximate · `use` line · [`src/serve/describe.rs:19`](../../../../../src/serve/describe.rs#L19)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/serve/describe.rs:20`](../../../../../src/serve/describe.rs#L20)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:21`](../../../../../src/serve/describe.rs#L21)
- [module `ikarita::serve::http`](http.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:15`](../../../../../src/serve/describe.rs#L15)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/describe.rs:16`](../../../../../src/serve/describe.rs#L16)
- [module `ikarita::shown`](../shown.md) · approximate · `use` line · [`src/serve/describe.rs:22`](../../../../../src/serve/describe.rs#L22)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line · [`src/serve/describe.rs:23`](../../../../../src/serve/describe.rs#L23)
- [module `ikarita::snapshot_map`](../snapshot_map.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:24`](../../../../../src/serve/describe.rs#L24)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/open/served.rs:19`](../../../../../src/commands/open/served.rs#L19)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:8`](../../../../../src/serve/routes.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
