---
type: Part
title: "templates templates"
description: "Templates: files `8 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `bike-workshop`](../@root.md) › templates `templates`

# templates `templates`

- Kind: templates
- Code: [`templates/`](../../../../templates/)

## What it does

- Files: `8 .php`
- Folders: `Bikes, Desk, Repairs, element, layout`

## Entry points and pages

None.

## Uses

- [static folder `webroot`](webroot.md) · exact · 1 relation of a part inside · [`templates/layout/default.php:2`](../../../../templates/layout/default.php#L2)

## Used by

- [folder `src`](src.md) · exact · 3 relations of parts inside · [`src/Controller/BikesController.php:10`](../../../../src/Controller/BikesController.php#L10)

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

This part has 5 parts inside, 2 related parts outside and 8 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__webroot["static folder webroot"]:::outside
  subgraph php_app___Aroot__templates ["templates templates"]
    php_app___Aroot__templates___Pb_Pikes["templates Bikes"]
    php_app___Aroot__templates___Pd_Pesk["templates Desk"]
    php_app___Aroot__templates___Pr_Pepairs["templates Repairs"]
    php_app___Aroot__templates__element["templates element"]
    php_app___Aroot__templates__layout["templates layout"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pb_Pikes
  php_app___Aroot__src --> php_app___Aroot__templates___Pd_Pesk
  php_app___Aroot__src --> php_app___Aroot__templates___Pr_Pepairs
  php_app___Aroot__templates___Pb_Pikes --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pb_Pikes --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pd_Pesk --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pr_Pepairs --> php_app___Aroot__templates__layout
  php_app___Aroot__templates__layout --> php_app___Aroot__webroot
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Bikes`](templates/+b+ikes.md) · Templates: files `2 .php`. · uses 2, used by 1
- [templates `templates/Desk`](templates/+d+esk.md) · Templates: files `2 .php`. · uses 1, used by 1
- [templates `templates/Repairs`](templates/+r+epairs.md) · Templates: files `2 .php`. · uses 1, used by 1

### Row 2

- [templates `templates/element`](templates/element.md) · Templates: files `1 .php`. · uses 0, used by 1
- [templates `templates/layout`](templates/layout.md) · Templates: files `1 .php`. · uses 1, used by 3
