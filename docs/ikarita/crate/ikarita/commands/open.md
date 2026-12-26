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

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · 4 relations of parts inside · [`src/commands/open/differs.rs:9`](../../../../../src/commands/open/differs.rs#L9)
- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · 2 relations of parts inside · [`src/commands/open/browser.rs:12`](../../../../../src/commands/open/browser.rs#L12)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · 1 relation of a part inside · [`src/commands/open/reasons.rs:9`](../../../../../src/commands/open/reasons.rs#L9)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 2 relations of parts inside · [`src/commands/open/differs.rs:10`](../../../../../src/commands/open/differs.rs#L10)
- [crate `ikarita-view`](../../ikarita-view.md) · approximate · path in the code, and 2 relations of parts inside · [`src/commands/open.rs:107`](../../../../../src/commands/open.rs#L107)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands/open.rs:14`](../../../../../src/commands/open.rs#L14)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open.rs:16`](../../../../../src/commands/open.rs#L16)
- [module `ikarita::history`](../history.md) · approximate · 5 relations of parts inside · [`src/commands/open.rs:17`](../../../../../src/commands/open.rs#L17)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open.rs:18`](../../../../../src/commands/open.rs#L18)
- [module `ikarita::output`](../output.md) · approximate · 1 relation of a part inside · [`src/commands/open/result.rs:10`](../../../../../src/commands/open/result.rs#L10)
- [module `ikarita::position`](../position.md) · approximate · `use` line, path in the code · [`src/commands/open.rs:19`](../../../../../src/commands/open.rs#L19)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open.rs:20`](../../../../../src/commands/open.rs#L20)
- [module `ikarita::serve`](../serve.md) · approximate · 4 relations of parts inside · [`src/commands/open/served.rs:22`](../../../../../src/commands/open/served.rs#L22)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/open.rs:21`](../../../../../src/commands/open.rs#L21)
- [module `ikarita::sharing`](../sharing.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:22`](../../../../../src/commands/open.rs#L22)
- [module `ikarita::shown`](../shown.md) · approximate · 2 relations of parts inside · [`src/commands/open/result.rs:11`](../../../../../src/commands/open/result.rs#L11)
- [module `ikarita::skill`](../skill.md) · approximate · path in the code, and 1 relation of a part inside · [`src/commands/open.rs:128`](../../../../../src/commands/open.rs#L128)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/open.rs:23`](../../../../../src/commands/open.rs#L23)
- [module `ikarita::unread_json`](../unread_json.md) · approximate · 2 relations of parts inside · [`src/commands/open/differs.rs:15`](../../../../../src/commands/open/differs.rs#L15)
- [module `ikarita::write`](../write.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:19`](../../../../../src/commands/open/page_file.rs#L19)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line · [`src/cli.rs:15`](../../../../../src/cli.rs#L15)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 19 related parts outside and 35 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::open::page_file`](open/page_file.md) · Where `open` writes the page (10c, "The page file" and "--out"): the cache folder of the user and the name of the page, the write with a temporary file and a rename, the cleanup of old pages, and the checks and the write of `--out`. · uses 6, used by 0
- [module `ikarita::commands::open::result`](open/result.md) · The result of `open` (10c, "The text output"; 10d, `open`): the text lines, or one JSON document. · uses 4, used by 0
- [module `ikarita::commands::open::served`](open/served.md) · `open` in a terminal (23b, D347): the page of the mode `local` with the flag `served`, sent by the local server; the browser opens on its address, the tool prints two lines and waits until the person stops it. · uses 13, used by 0

### Row 2

- [module `ikarita::commands::open::browser`](open/browser.md) · The browser (10c, "The browser"): `open` on macOS, `xdg-open` on Linux, with the absolute path of the page and no `#`. · uses 2, used by 1
- [module `ikarita::commands::open::differs`](open/differs.md) · What each address does now that it did not do before, for one change of the page of the local server (36b): made when the person selects the change, and kept while the server runs. · uses 5, used by 1
- [module `ikarita::commands::open::reasons`](open/reasons.md) · Gives the page of the local server the reasons of the changes: the commits since the compared point with the words of their messages, and the files that are not committed. · uses 5, used by 1
