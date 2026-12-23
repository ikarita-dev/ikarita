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

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/serve/describe.rs:6`](../../../../../src/serve/describe.rs#L6)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:7`](../../../../../src/serve/describe.rs#L7)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:8`](../../../../../src/serve/describe.rs#L8)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:13`](../../../../../src/serve/describe.rs#L13)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/serve/describe.rs:14`](../../../../../src/serve/describe.rs#L14)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/serve/describe.rs:15`](../../../../../src/serve/describe.rs#L15)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:16`](../../../../../src/serve/describe.rs#L16)
- [module `ikarita::serve::http`](http.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:11`](../../../../../src/serve/describe.rs#L11)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/describe.rs:12`](../../../../../src/serve/describe.rs#L12)
- [module `ikarita::shown`](../shown.md) · approximate · `use` line · [`src/serve/describe.rs:17`](../../../../../src/serve/describe.rs#L17)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line · [`src/serve/describe.rs:18`](../../../../../src/serve/describe.rs#L18)
- [module `ikarita::snapshot_map`](../snapshot_map.md) · approximate · `use` line, path in the code · [`src/serve/describe.rs:19`](../../../../../src/serve/describe.rs#L19)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/open/served.rs:15`](../../../../../src/commands/open/served.rs#L15)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:10`](../../../../../src/serve/routes.rs#L10)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
