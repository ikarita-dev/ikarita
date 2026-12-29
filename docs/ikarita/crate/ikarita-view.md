---
type: Part
title: "crate ikarita-view"
description: "The view: the HTML, the style and the script of the interactive page, without data."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-view`

# crate `ikarita-view`

- Kind: crate
- Output: library
- Code: [`crates/view/src/lib.rs`](../../../crates/view/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The view: the HTML, the style and the script of the interactive page, without data.

The doc comment:

> The view: the HTML, the style and the script of the interactive page, without data.
>
> The files are in `files/` (16a, "The view"): `view.html` with one token
> at each place where the local page and the view of the share service
> differ, `ground.js`, and the style and the script in files of at most
> 350 lines, joined here in one fixed order at build time. This crate
> gives the local page of `open`: one file with everything inline (12a),
> with a content policy that allows only its own inline blocks (12g),
> and the six files of the view of the share service (`service`). Each
> of the three deliveries (`Mode`) holds the same source files, without
> the script files that it can never run (D335).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line · [`crates/view/Cargo.toml:13`](../../../crates/view/Cargo.toml#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 4 relations of parts inside · [`Cargo.toml:90`](../../../Cargo.toml#L90)
- [crate `xtask`](xtask.md) · exact · Cargo dependency, and 4 relations of parts inside · [`xtask/Cargo.toml:14`](../../../xtask/Cargo.toml#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_view("crate ikarita-view · library"):::this
  crate__xtask("crate xtask · binary")
  crate__ikarita --> crate__ikarita_view
  crate__ikarita_view --> crate__ikarita_model
  crate__xtask --> crate__ikarita_view
  classDef this stroke-width:3px
```

## Inside

This part has 8 parts inside, 2 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__xtask("crate xtask · binary"):::outside
  subgraph crate__ikarita_view ["crate ikarita-view · library"]
    crate__ikarita_view__comments["module comments"]
    crate__ikarita_view__later["module later"]
    crate__ikarita_view__modes["module modes"]
    crate__ikarita_view__phone["module phone"]
    crate__ikarita_view__policy["module policy"]
    crate__ikarita_view__served["module served"]
    crate__ikarita_view__service["module service"]
    crate__ikarita_view__static_folder_files["static folder files"]
  end
  crate__ikarita -.-> crate__ikarita_view__served
  crate__xtask -.-> crate__ikarita_view__service
  crate__ikarita_view__modes -.-> crate__ikarita_view__served
  crate__ikarita_view__phone -.-> crate__ikarita_view__comments
  crate__ikarita_view__phone --> crate__ikarita_view__static_folder_files
  crate__ikarita_view__served -.-> crate__ikarita_view__comments
  crate__ikarita_view__served -.-> crate__ikarita_view__phone
  crate__ikarita_view__served --> crate__ikarita_view__static_folder_files
  crate__ikarita_view__service -.-> crate__ikarita_view__phone
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-view::later`](ikarita-view/later.md) · The two scripts of a page of the tool: the code of the first picture, and the code that can wait until after it (12g, D1142). · uses 0, used by 0
- [module `ikarita-view::modes`](ikarita-view/modes.md) · The three deliveries of the page, and the script files that each one leaves out (12a, 16a, D335). · uses 1, used by 0
- [module `ikarita-view::policy`](ikarita-view/policy.md) · The content policy of the local page (12g, "The content policy"): a `<meta http-equiv="Content-Security-Policy">` that allows no outside source, and only the inline script and style blocks of the page, each by the SHA-256 hash of its exact text. · uses 0, used by 0
- [module `ikarita-view::service`](ikarita-view/service.md) · The view of the share service (16a, "The view"; 14b, "The views"): six files at `/v/<version>/`, with no inline script and no inline style, so that the content policy of the service needs no hash (14e). · uses 1, used by 1

### Row 2

- [module `ikarita-view::served`](ikarita-view/served.md) · The parts of the page that need the local server: the edit of a description (29c; D526) and the text of a file (34a). · uses 3, used by 2

### Row 3

- [module `ikarita-view::comments`](ikarita-view/comments.md) · Leaves out the comment lines of the script and the style in each delivery of the page, so a person downloads less and the source keeps its explanations. · uses 0, used by 2
- [module `ikarita-view::phone`](ikarita-view/phone.md) · The layout for a narrow screen (12h): `phone.css` and `phone.js`, which a page loads by their address only in a window under 1024 px, and the loader of them, `narrow.js`. · uses 2, used by 2
- [static folder `crates/view/files`](ikarita-view/static-folder-files.md) · Static folder: files `51 .js, 17 .css, 1 .html`. · uses 0, used by 2
