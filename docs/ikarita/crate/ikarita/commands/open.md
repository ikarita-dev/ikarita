---
type: Part
title: "module ikarita::commands::open"
description: "`<name> open` (10c): writes the interactive page of the working folder, with the changes that are not committed, and opens it in the browser (D61, D89): from the local server, or as one file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::open`

# module `ikarita::commands::open`

- Kind: module
- Code: [`src/commands/open.rs`](../../../../../src/commands/open.rs)

## What it does

> `<name> open` (10c): writes the interactive page of the working folder,
> with the changes that are not committed, and opens it in the browser
> (D61, D89): from the local server, or as one file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · 4 relations of parts inside · [`src/commands/open/differs.rs:9`](../../../../../src/commands/open/differs.rs#L9)
- [crate `ikarita-exec`](../../ikarita-exec.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands/open.rs:17`](../../../../../src/commands/open.rs#L17)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · 1 relation of a part inside · [`src/commands/open/reasons.rs:9`](../../../../../src/commands/open/reasons.rs#L9)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 4 relations of parts inside · [`src/commands/open/background.rs:12`](../../../../../src/commands/open/background.rs#L12)
- [crate `ikarita-view`](../../ikarita-view.md) · approximate · path in the code, and 2 relations of parts inside · [`src/commands/open.rs:133`](../../../../../src/commands/open.rs#L133)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands/open.rs:19`](../../../../../src/commands/open.rs#L19)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open.rs:21`](../../../../../src/commands/open.rs#L21)
- [module `ikarita::history`](../history.md) · approximate · `use` line, and 6 relations of parts inside · [`src/commands/open.rs:22`](../../../../../src/commands/open.rs#L22)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands/open.rs:23`](../../../../../src/commands/open.rs#L23)
- [module `ikarita::output`](../output.md) · approximate · 1 relation of a part inside · [`src/commands/open/result.rs:12`](../../../../../src/commands/open/result.rs#L12)
- [module `ikarita::parse_child`](../parse_child.md) · approximate · 2 relations of parts inside · [`src/commands/open/background.rs:48`](../../../../../src/commands/open/background.rs#L48)
- [module `ikarita::position`](../position.md) · approximate · `use` line, path in the code · [`src/commands/open.rs:24`](../../../../../src/commands/open.rs#L24)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/open.rs:25`](../../../../../src/commands/open.rs#L25)
- [module `ikarita::secret`](../secret.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:18`](../../../../../src/commands/open/page_file.rs#L18)
- [module `ikarita::serve`](../serve.md) · approximate · 12 relations of parts inside · [`src/commands/open/background.rs:20`](../../../../../src/commands/open/background.rs#L20)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/open.rs:26`](../../../../../src/commands/open.rs#L26)
- [module `ikarita::sharing`](../sharing.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:27`](../../../../../src/commands/open.rs#L27)
- [module `ikarita::shown`](../shown.md) · approximate · 2 relations of parts inside · [`src/commands/open/result.rs:14`](../../../../../src/commands/open/result.rs#L14)
- [module `ikarita::skill`](../skill.md) · approximate · path in the code · [`src/commands/open.rs:215`](../../../../../src/commands/open.rs#L215)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/open.rs:28`](../../../../../src/commands/open.rs#L28)
- [module `ikarita::unread_json`](../unread_json.md) · approximate · 2 relations of parts inside · [`src/commands/open/differs.rs:15`](../../../../../src/commands/open/differs.rs#L15)
- [module `ikarita::write`](../write.md) · approximate · 3 relations of parts inside · [`src/commands/open/background.rs:115`](../../../../../src/commands/open/background.rs#L115)

Indirect: 5 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](../binary-ikarita.md) · approximate · 2 relations of parts inside · [`src/main.rs:25`](../../../../../src/main.rs#L25)
- [module `ikarita::cli`](../cli.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/cli.rs:17`](../../../../../src/cli.rs#L17)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 9 parts inside, 22 related parts outside and 60 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::open::result`](open/result.md) · The result of `open` (10c, "The text output"; 10d, `open`): the text lines, or one JSON document. · uses 7, used by 0

### Row 2

- [module `ikarita::commands::open::background`](open/background.md) · `open` for an agent or a script (23c, D1021): the command starts the tool again, the second run serves the page and continues, and the command returns. · uses 9, used by 3
- [module `ikarita::commands::open::running`](open/running.md) · The server with no terminal that runs for a repository (23c): its port and its key are in one file beside the page in the cache folder, which only this user can read. · uses 3, used by 1
- [module `ikarita::commands::open::served`](open/served.md) · The page of the local server (23b, D347): the page of the mode `local` with the flag `served`. · uses 14, used by 2

### Row 3

- [module `ikarita::commands::open::browser`](open/browser.md) · The browser (10c, "The browser"): `open` on macOS, `xdg-open` on Linux, with the absolute path of the page and no `#`. · uses 2, used by 2
- [module `ikarita::commands::open::differs`](open/differs.md) · What each address does now that it did not do before, for one change of the page of the local server (36b): made when the person selects the change, and kept while the server runs. · uses 5, used by 1
- [module `ikarita::commands::open::next_map`](open/next_map.md) · The map that the next `open` compares with (13a, D1107): the look of this page is at `HEAD`, so after a commit the next page compares with this commit. · uses 6, used by 2
- [module `ikarita::commands::open::page_file`](open/page_file.md) · Where `open` writes the page (10c, "The page file" and "--out"): the cache folder of the user and the name of the page, the write with a temporary file and a rename, the cleanup of old pages, and the checks and the write of `--out`. · uses 6, used by 1
- [module `ikarita::commands::open::reasons`](open/reasons.md) · Gives the page of the local server the reasons of the changes: the commits since the compared point with the words of their messages, and the files that are not committed. · uses 5, used by 1
