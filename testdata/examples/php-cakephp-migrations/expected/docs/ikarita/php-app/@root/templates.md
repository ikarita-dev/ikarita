---
type: Part
title: "templates templates"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `choir`](../@root.md) › templates `templates`

# templates `templates`

- Kind: templates
- Code: [`templates/`](../../../../templates/)

## What it does

- Files: `2 .php`
- Folders: `Concerts, Songs`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](src.md) · exact · 2 relations of parts inside · [`src/Controller/ConcertsController.php:10`](../../../../src/Controller/ConcertsController.php#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]
  php_app___Aroot__templates["templates templates"]:::this
  php_app___Aroot__src --> php_app___Aroot__templates
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__templates ["templates templates"]
    php_app___Aroot__templates___Pc_Poncerts["templates Concerts"]
    php_app___Aroot__templates___Ps_Pongs["templates Songs"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pc_Poncerts
  php_app___Aroot__src --> php_app___Aroot__templates___Ps_Pongs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Concerts`](templates/+c+oncerts.md) · Templates: files `1 .php`. · uses 0, used by 1
- [templates `templates/Songs`](templates/+s+ongs.md) · Templates: files `1 .php`. · uses 0, used by 1
