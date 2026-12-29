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
> - `{{AGENT_STEPS}}` is the part `agent-steps.html`: what the agent does
>   with that line, the same on the home page and on the page `Start`.
> - Each page of the guide also gets its menu (`{{GUIDE_MENU}}`) and the
>   link to the next page (`{{GUIDE_NEXT}}`), from `site/guide.rs`.
> - Each page of the Docs gets the menu of its groups (`{{DOCS_MENU}}`),
>   and the first one the list of all pages (`{{DOCS_GROUPS}}`), from
>   `site/docs.rs`.
> - `{{FRAMEWORKS}}` and `{{FRAMEWORKS_SHORT}}` are the tables of the frameworks,
>   from the code (39b);
> - `{{GENERAL_LIMITS}}` is the list of what each map does not look for,
>   from the core, and `{{SERVICES}}` the number of services and
>   databases of the catalog.
> - `site.css` is the style files of `css/` in the order of `STYLES`;
>   `site.js` is the licence comment and `site.js`.
> - The fonts with their licence texts, the pictures and the icon are
>   copied as they are.
> - `install.sh`, `llms.txt` (30a), `setup.md` (30b) and `robots.txt` get
>   `{{NAME}}`, `{{NAME_UPPER}}` and `{{VERSION}}`: the install script
>   installs the version of the site by default (D531).
> - `sitemap.xml` has the address of each page that a search engine may
>   read: the home page, the privacy page, the guide and the Docs (D696).
> - `example.html` and `example-rails.html` are the view of this version
>   with the snapshot of a bike workshop in its data block
>   (`example/next.json`, `example/rails.json`), for the live map of the
>   home page.
> - `examples/<name>.html` are the maps of known public projects, and
>   `examples.html` is the page that shows them: see `site/projects.rs`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 1 relation of a part inside · [`xtask/src/site.rs:46`](../../../../xtask/src/site.rs#L46)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`xtask/src/site.rs:47`](../../../../xtask/src/site.rs#L47)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · `use` line, and 2 relations of parts inside · [`xtask/src/site.rs:48`](../../../../xtask/src/site.rs#L48)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/site.rs:50`](../../../../xtask/src/site.rs#L50)

## Used by

- [module `xtask::view`](view.md) · approximate · `use` line · [`xtask/src/view.rs:29`](../../../../xtask/src/view.rs#L29)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__xtask__error["module error"]
  crate__xtask__site["module site"]:::this
  crate__xtask__view["module view"]
  crate__xtask__site -.-> crate__ikarita_core
  crate__xtask__site -.-> crate__ikarita_model
  crate__xtask__site -.-> crate__ikarita_view
  crate__xtask__site -.-> crate__xtask__error
  crate__xtask__view -.-> crate__xtask__site
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  subgraph crate__xtask__site ["module site"]
    crate__xtask__site__docs["module docs"]
    crate__xtask__site__frameworks["module frameworks"]
    crate__xtask__site__guide["module guide"]
    crate__xtask__site__projects["module projects"]
  end
  crate__xtask__site__frameworks -.-> crate__ikarita_core
  crate__xtask__site__projects -.-> crate__ikarita_view
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::site::docs`](site/docs.md) · Keeps the six groups of the Docs with the address, the title and one line of each page, and makes their menu and the list on the first page. · uses 0, used by 0
- [module `xtask::site::frameworks`](site/frameworks.md) · Writes the tables of the frameworks of the site from the table of the code, so a page never promises what a test does not prove. · uses 1, used by 0
- [module `xtask::site::guide`](site/guide.md) · Holds the pages of the guide, its menu and its link to the next page, and the old pages that only lead to the Docs. · uses 0, used by 0
- [module `xtask::site::projects`](site/projects.md) · The maps of known public projects (the page Examples): for each file `share-service/site/examples/<name>.json`, a snapshot at one commit of the project, one page `site/examples/<name>.html`. · uses 1, used by 0
