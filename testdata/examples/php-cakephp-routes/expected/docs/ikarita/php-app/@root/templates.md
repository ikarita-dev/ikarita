---
type: Part
title: "templates templates"
description: "Templates: files `10 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `garden`](../@root.md) › templates `templates`

# templates `templates`

- Kind: templates
- Code: [`templates/`](../../../../templates/)

## What it does

- Files: `10 .php`
- Folders: `Admin, GardenBeds, Pages, element, email, …`

## Entry points and pages

None.

## Uses

None.

## Used by

- [CakePHP plugins `plugins`](plugins.md) · exact · 1 relation of a part inside · [`plugins/Seeds/templates/Packets/index.php`](../../../../plugins/Seeds/templates/Packets/index.php)
- [folder `src`](src.md) · exact · 5 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../src/Controller/Admin/DashboardController.php#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins["CakePHP plugins plugins"]
  php_app___Aroot__src["folder src"]
  php_app___Aroot__templates["templates templates"]:::this
  php_app___Aroot__plugins --> php_app___Aroot__templates
  php_app___Aroot__src --> php_app___Aroot__templates
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__templates ["templates templates"]
    php_app___Aroot__templates___Pa_Pdmin["templates Admin"]
    php_app___Aroot__templates___Pg_Parden_Pb_Peds["templates GardenBeds"]
    php_app___Aroot__templates___Pp_Pages["templates Pages"]
    php_app___Aroot__templates__element["templates element"]
    php_app___Aroot__templates__email["templates email"]
    php_app___Aroot__templates__layout["templates layout"]
  end
  php_app___Aroot__plugins --> php_app___Aroot__templates__layout
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin
  php_app___Aroot__src --> php_app___Aroot__templates___Pg_Parden_Pb_Peds
  php_app___Aroot__src --> php_app___Aroot__templates__email
  php_app___Aroot__templates___Pa_Pdmin --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pg_Parden_Pb_Peds --> php_app___Aroot__templates__layout
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Admin`](templates/+a+dmin.md) · Templates: files `1 .php`. · uses 1, used by 1
- [templates `templates/GardenBeds`](templates/+g+arden+b+eds.md) · Templates: files `4 .php`. · uses 1, used by 1
- [templates `templates/Pages`](templates/+p+ages.md) · Templates: files `1 .php`. · uses 0, used by 0
- [templates `templates/element`](templates/element.md) · Templates: files `1 .php`. · uses 0, used by 0
- [templates `templates/email`](templates/email.md) · Templates: files `2 .php`. · uses 0, used by 1

### Row 2

- [templates `templates/layout`](templates/layout.md) · Templates: files `1 .php`. · uses 0, used by 3
