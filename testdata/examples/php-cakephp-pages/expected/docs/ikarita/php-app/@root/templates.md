---
type: Part
title: "templates templates"
description: "Templates: files `11 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `reading-room`](../@root.md) › templates `templates`

# templates `templates`

- Kind: templates
- Code: [`templates/`](../../../../templates/)

## What it does

- Files: `11 .php`
- Folders: `Admin, Books, Members, Notes, element, …`

## Entry points and pages

None.

## Uses

- [static folder `webroot`](webroot.md) · exact · 1 relation of a part inside · [`templates/layout/default.php:1`](../../../../templates/layout/default.php#L1)

## Used by

- [folder `src`](src.md) · exact · 4 relations of parts inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../src/Controller/Admin/ReportsController.php#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]
  php_app___Aroot__webroot["static folder webroot"]
  php_app___Aroot__templates["templates templates"]:::this
  php_app___Aroot__src --> php_app___Aroot__templates
  php_app___Aroot__templates --> php_app___Aroot__webroot
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 2 related parts outside and 10 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__webroot["static folder webroot"]:::outside
  subgraph php_app___Aroot__templates ["templates templates"]
    php_app___Aroot__templates___Pa_Pdmin["templates Admin"]
    php_app___Aroot__templates___Pb_Pooks["templates Books"]
    php_app___Aroot__templates___Pm_Pembers["templates Members"]
    php_app___Aroot__templates___Pn_Potes["templates Notes"]
    php_app___Aroot__templates__element["templates element"]
    php_app___Aroot__templates__layout["templates layout"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin
  php_app___Aroot__src --> php_app___Aroot__templates___Pb_Pooks
  php_app___Aroot__src --> php_app___Aroot__templates___Pm_Pembers
  php_app___Aroot__src --> php_app___Aroot__templates___Pn_Potes
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pn_Potes --> php_app___Aroot__templates__layout
  php_app___Aroot__templates__layout --> php_app___Aroot__webroot
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Admin`](templates/+a+dmin.md) · Templates: files `2 .php`. · uses 0, used by 1
- [templates `templates/Books`](templates/+b+ooks.md) · Templates: files `3 .php`. · uses 2, used by 1
- [templates `templates/Members`](templates/+m+embers.md) · Templates: files `2 .php`. · uses 2, used by 1
- [templates `templates/Notes`](templates/+n+otes.md) · Templates: files `1 .php`. · uses 1, used by 1

### Row 2

- [templates `templates/element`](templates/element.md) · Templates: files `2 .php`. · uses 0, used by 2
- [templates `templates/layout`](templates/layout.md) · Templates: files `1 .php`. · uses 1, used by 3
