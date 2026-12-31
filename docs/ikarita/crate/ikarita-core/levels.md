---
type: Part
title: "module ikarita-core::levels"
description: "The levels of the map (07b, D31, D41, D50): the parts of each level, its boxes and lines, the picture that the places need (08a), its counts, and where the page starts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::levels`

# module `ikarita-core::levels`

- Kind: module
- Code: [`crates/core/src/levels.rs`](../../../../crates/core/src/levels.rs)

## What it does

> The levels of the map (07b, D31, D41, D50): the parts of each level,
> its boxes and lines, the picture that the places need (08a), its
> counts, and where the page starts.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/core/src/levels.rs:15`](../../../../crates/core/src/levels.rs#L15)
- [module `ikarita-core::addresses`](addresses.md) · approximate · 1 relation of a part inside · [`crates/core/src/levels/beside.rs:11`](../../../../crates/core/src/levels/beside.rs#L11)
- [module `ikarita-core::build`](build.md) · approximate · 2 relations of parts inside · [`crates/core/src/levels/beside.rs:12`](../../../../crates/core/src/levels/beside.rs#L12)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/levels.rs:17`](../../../../crates/core/src/levels.rs#L17)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/core/src/levels.rs:18`](../../../../crates/core/src/levels.rs#L18)
- [module `ikarita-core::tree`](tree.md) · approximate · `use` line · [`crates/core/src/levels.rs:19`](../../../../crates/core/src/levels.rs#L19)

Indirect: 27 more parts, through the parts above.

## Used by

- [module `ikarita-core::change`](change.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/change.rs:17`](../../../../crates/core/src/change.rs#L17)
- [module `ikarita-core::flow`](flow.md) · approximate · 6 relations of parts inside · [`crates/core/src/flow/around.rs:10`](../../../../crates/core/src/flow/around.rs#L10)
- [module `ikarita-core::impact`](impact.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:11`](../../../../crates/core/src/impact.rs#L11)
- [module `ikarita-core::neighbours`](neighbours.md) · approximate · `use` line · [`crates/core/src/neighbours.rs:12`](../../../../crates/core/src/neighbours.rs#L12)
- [module `ikarita-core::pages`](pages.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/pages.rs:24`](../../../../crates/core/src/pages.rs#L24)
- [module `ikarita-core::places`](places.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/core/src/places.rs:31`](../../../../crates/core/src/places.rs#L31)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, path in the code, and 29 relations of parts inside · [`crates/core/src/request.rs:37`](../../../../crates/core/src/request.rs#L37)
- [module `ikarita-core::run`](run.md) · approximate · path in the code · [`crates/core/src/run.rs:92`](../../../../crates/core/src/run.rs#L92)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 6 related parts outside and 24 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::levels::beside`](levels/beside.md) · Puts the other Apps, data, services and jobs of the repository into the picture of the App in the root folder, so that the repository has one first picture. · uses 6, used by 0
- [module `ikarita-core::levels::home`](levels/home.md) · Chooses the part that the page opens first: the only app, or the only app that answers requests. · uses 3, used by 0
- [module `ikarita-core::levels::texts`](levels/texts.md) · The texts of the path row and of the head of a picture (20b, "The path row", "The frame and its head"). · uses 3, used by 0

### Row 2

- [module `ikarita-core::levels::lines`](levels/lines.md) · The lines of each level of one map (07b, "How a relation shows on a level", D50), and the boxes that they need. · uses 2, used by 1
- [module `ikarita-core::levels::one_map`](levels/one_map.md) · The levels of one map, and one level of now with the compared map (07b, "With a compared map"). · uses 6, used by 1

### Row 3

- [module `ikarita-core::levels::folders`](levels/folders.md) · The folders of the map (20a, "Which folders become a box", D250, D251): the folders of the repository that hold two or more Apps or folder boxes, their holders, their items and their names `dir:<path>`. · uses 1, used by 4
- [module `ikarita-core::levels::index`](levels/~69ndex.md) · The tree of the parts of one map, by number: the parent, the children and the chain of each part. · uses 2, used by 2
