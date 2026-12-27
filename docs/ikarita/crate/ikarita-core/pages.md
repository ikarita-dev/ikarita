---
type: Part
title: "module ikarita-core::pages"
description: "The committed map (09a–09e, D71, D101, D110, D113): the bytes of each file of the folder `docs/<name>/`, made in memory from the map data."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::pages`

# module `ikarita-core::pages`

- Kind: module
- Code: [`crates/core/src/pages.rs`](../../../../crates/core/src/pages.rs)

## What it does

> The committed map (09a–09e, D71, D101, D110, D113): the bytes of each
> file of the folder `docs/<name>/`, made in memory from the map data.
> The core writes no file: it gives each file as a path and bytes.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 14 relations of parts inside · [`crates/core/src/pages.rs:21`](../../../../crates/core/src/pages.rs#L21)
- [module `ikarita-core::addresses`](addresses.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/names.rs:219`](../../../../crates/core/src/pages/names.rs#L219)
- [module `ikarita-core::hash`](hash.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/names.rs:10`](../../../../crates/core/src/pages/names.rs#L10)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/pages.rs:23`](../../../../crates/core/src/pages.rs#L23)
- [module `ikarita-core::neighbours`](neighbours.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/pages.rs:24`](../../../../crates/core/src/pages.rs#L24)
- [module `ikarita-core::places`](places.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/levels.rs:15`](../../../../crates/core/src/pages/levels.rs#L15)
- [module `ikarita-core::reach`](reach.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/pages.rs:25`](../../../../crates/core/src/pages.rs#L25)
- [module `ikarita-core::request`](request.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/request.rs:12`](../../../../crates/core/src/pages/request.rs#L12)
- [module `ikarita-core::services`](services.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/names.rs:219`](../../../../crates/core/src/pages/names.rs#L219)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-core::entries`](entries.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/entries.rs:15`](../../../../crates/core/src/entries.rs#L15)
- [module `ikarita-core::touched`](touched.md) · approximate · 1 relation of a part inside · [`crates/core/src/touched/parts.rs:11`](../../../../crates/core/src/touched/parts.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 13 parts inside, 10 related parts outside and 53 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::pages::index`](pages/~69ndex.md) · The index of one level for its pages: each line by its pair, the lines of each box, and the outside boxes. · uses 2, used by 0
- [module `ikarita-core::pages::items`](pages/items.md) · The items of "Entry points and pages" (D33, D43), made one time for the whole map. · uses 3, used by 0
- [module `ikarita-core::pages::names`](pages/names.md) · The path of the page of each part (09a, "The file of each part", D150): the encoding `E` of a name, the encoding `F` of a folder, the path of each role, and the two rules of each segment. · uses 4, used by 0
- [module `ikarita-core::pages::part_page`](pages/part_page.md) · The page of a part (09c, "The page of a part", D110, D113): the header, the path, the heading and the facts, what it is used for (a service, a web address or a data store), what it does, what is not known from the code, the entry points and pages, Uses, Used by, the addresses to check, Neighbours and Inside. · uses 8, used by 0

### Row 2

- [module `ikarita-core::pages::readme`](pages/readme.md) · The README page of the committed map (09c, "The README page", D101): level 1, what the map did not look for, and the parts with no description. · uses 5, used by 3
- [module `ikarita-core::pages::relations`](pages/relations.md) · The sections of a page of a part that come from its relations and its items (09c): "Entry points and pages", "Uses", "Used by" and "Neighbours". · uses 7, used by 1

### Row 3

- [module `ikarita-core::pages::levels`](pages/levels.md) · The picture of a level, its limit, and the list of its parts by row (09b, "The limit of a picture", "The list of the parts by row"): level 1 in the README, and the inside of a part. · uses 5, used by 2
- [module `ikarita-core::pages::mermaid`](pages/mermaid.md) · The Mermaid pictures of the committed map (09b, "The pictures"): the identifier and the box of a part, the line of a relation, the order of the lines of a picture, and the limit of a picture (D114, D123). · uses 3, used by 2
- [module `ikarita-core::pages::used_for`](pages/used_for.md) · `## Used for` of the page of an outside service, a web address and a data store (22d, D322): each part that uses it, grouped by the path of its parent, with its description and how the code reaches it. · uses 3, used by 1

### Row 4

- [module `ikarita-core::pages::request`](pages/request.md) · The path of a request on the README page (33b, "The committed map and a share"): for each App with stations, where a request comes in, which code answers it, where the data is and which folders give the pages and the files for the browser. · uses 3, used by 1
- [module `ikarita-core::pages::text`](pages/text.md) · Text from the code in a page (09a, "A YAML string"; 09c, "Links", "Text from the code"): the code span, the YAML string, the summary on one line, the targets of the links and the quote of a doc comment. · uses 1, used by 8
- [module `ikarita-core::pages::to_check`](pages/to_check.md) · Writes in the committed map which addresses to check after a change of a file: a template, a controller, a model, or each file of a Go package. · uses 4, used by 2
- [module `ikarita-core::pages::words`](pages/words.md) · The words of a page (09b, "The words of a page"), the name and the title of a part, and its summary (09a, "The description in the header"). · uses 4, used by 6
