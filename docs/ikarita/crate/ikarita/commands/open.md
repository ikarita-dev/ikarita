---
type: Part
title: "module ikarita::commands::open"
description: "`<name> open` (10c): writes the interactive page of the working folder, with the changes that are not committed, as one file, and opens it in the browser (D61, D89)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::open`

# module `ikarita::commands::open`

- Kind: module
- Code: [`src/commands/open.rs`](../../../../../src/commands/open.rs)

## What it does

> `<name> open` (10c): writes the interactive page of the working folder,
> with the changes that are not committed, as one file, and opens it in
> the browser (D61, D89).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:12`](../../../../../src/commands/open/page_file.rs#L12)
- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · 2 relations of parts inside · [`src/commands/open/browser.rs:12`](../../../../../src/commands/open/browser.rs#L12)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:13`](../../../../../src/commands/open/page_file.rs#L13)
- [crate `ikarita-view`](../../ikarita-view.md) · approximate · path in the code, and 2 relations of parts inside · [`src/commands/open.rs:101`](../../../../../src/commands/open.rs#L101)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open.rs:12`](../../../../../src/commands/open.rs#L12)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open.rs:14`](../../../../../src/commands/open.rs#L14)
- [module `ikarita::history`](../history.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:15`](../../../../../src/commands/open.rs#L15)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open.rs:16`](../../../../../src/commands/open.rs#L16)
- [module `ikarita::output`](../output.md) · approximate · 1 relation of a part inside · [`src/commands/open/result.rs:10`](../../../../../src/commands/open/result.rs#L10)
- [module `ikarita::position`](../position.md) · approximate · `use` line, path in the code · [`src/commands/open.rs:17`](../../../../../src/commands/open.rs#L17)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open.rs:18`](../../../../../src/commands/open.rs#L18)
- [module `ikarita::serve`](../serve.md) · approximate · 3 relations of parts inside · [`src/commands/open/served.rs:17`](../../../../../src/commands/open/served.rs#L17)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open.rs:19`](../../../../../src/commands/open.rs#L19)
- [module `ikarita::sharing`](../sharing.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:20`](../../../../../src/commands/open.rs#L20)
- [module `ikarita::shown`](../shown.md) · approximate · 2 relations of parts inside · [`src/commands/open/result.rs:11`](../../../../../src/commands/open/result.rs#L11)
- [module `ikarita::skill`](../skill.md) · approximate · path in the code, and 1 relation of a part inside · [`src/commands/open.rs:122`](../../../../../src/commands/open.rs#L122)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/open.rs:21`](../../../../../src/commands/open.rs#L21)
- [module `ikarita::write`](../write.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:19`](../../../../../src/commands/open/page_file.rs#L19)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line · [`src/cli.rs:15`](../../../../../src/cli.rs#L15)
- [module `ikarita::commands::template`](template.md) · approximate · `use` line · [`src/commands/template.rs:9`](../../../../../src/commands/template.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 17 related parts outside and 23 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::open::page_file`](open/page_file.md) · Where `open` writes the page (10c, "The page file" and "--out"): the cache folder of the user and the name of the page, the write with a temporary file and a rename, the cleanup of old pages, and the checks and the write of `--out`. · uses 6, used by 0
- [module `ikarita::commands::open::result`](open/result.md) · The result of `open` (10c, "The text output"; 10d, `open`): the text lines, or one JSON document. · uses 4, used by 0
- [module `ikarita::commands::open::served`](open/served.md) · `open` and `template` in a terminal (23b, D347): the page of the mode `local` with the flag `served`, sent by the local server; the browser opens on its address, the tool prints two lines and waits until the person stops it. · uses 11, used by 0

### Row 2

- [module `ikarita::commands::open::browser`](open/browser.md) · The browser (10c, "The browser"): `open` on macOS, `xdg-open` on Linux, with the absolute path of the page and no `#`. · uses 2, used by 1
