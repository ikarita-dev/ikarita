---
type: Part
title: "module xtask::site"
description: "The files of the site of the share service (D180, 14e \"The pages of the service\"): `cargo xtask view` writes them into `share-service/assets/site/` from the sources in `share-service/site/`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::site`

# module `xtask::site`

- Kind: module
- Code: [`xtask/src/site.rs`](../../../../xtask/src/site.rs)

## What it does

> The files of the site of the share service (D180, 14e "The pages of
> the service"): `cargo xtask view` writes them into
> `share-service/assets/site/` from the sources in
> `share-service/site/`.
>
> - Each page gets the parts `{{HEAD}}`, `{{BAR}}` and `{{FOOT}}` of
>   `parts/`, the licence line of the site, and `{{NAME}}` and
>   `{{VERSION}}` (and `{{NAME_UPPER}}`, for a variable of the
>   environment). Only the tokens of the service stay: `{{DATE}}` (the
>   page `stopped`) and `{{REPORT}}` (the privacy page).
> - `{{PLATFORMS}}` is the part `platforms.html`: where the program runs
>   (D202), the same on the home page and on the page `Start`.
> - `{{PROMPT}}` is the part `prompt.html`: the line to paste into an
>   agent (D691), the same on the home page and in the guide.
> - Each page of the guide also gets its menu (`{{GUIDE_MENU}}`) and the
>   link to the next page (`{{GUIDE_NEXT}}`), from `GUIDE`.
> - `site.css` is the style files of `css/` in the order of `STYLES`;
>   `site.js` is the licence comment and `site.js`.
> - The fonts with their licence texts, the pictures and the icon are
>   copied as they are.
> - `install.sh`, `llms.txt` (30a), `setup.md` (30b) and `robots.txt` get
>   `{{NAME}}`, `{{NAME_UPPER}}` and `{{VERSION}}`: the install script
>   installs the version of the site by default (D531).
> - `sitemap.xml` has the address of each page that a search engine may
>   read: the home page, the privacy page and the guide (D696).
> - `example.html` and `example-rails.html` are the view of this version
>   with the snapshot of a bike workshop in its data block
>   (`example/next.json`, `example/rails.json`), for the live map of the
>   home page.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/site.rs:34`](../../../../xtask/src/site.rs#L34)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · `use` line, and 1 relation of a part inside · [`xtask/src/site.rs:35`](../../../../xtask/src/site.rs#L35)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/site.rs:37`](../../../../xtask/src/site.rs#L37)

## Used by

- [module `xtask::view`](view.md) · approximate · `use` line · [`xtask/src/view.rs:27`](../../../../xtask/src/view.rs#L27)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__xtask__error["module error"]
  crate__xtask__site["module site"]:::this
  crate__xtask__view["module view"]
  crate__xtask__site -.-> crate__ikarita_model
  crate__xtask__site -.-> crate__ikarita_view
  crate__xtask__site -.-> crate__xtask__error
  crate__xtask__view -.-> crate__xtask__site
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
