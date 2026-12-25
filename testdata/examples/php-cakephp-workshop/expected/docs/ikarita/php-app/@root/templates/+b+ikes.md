---
type: Part
title: "templates templates/Bikes"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Bikes`

# templates `templates/Bikes`

- Kind: templates
- Code: [`templates/Bikes/`](../../../../../templates/Bikes/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/element`](element.md) · exact · includes `element/bike.php` · [`templates/Bikes/search.php:1`](../../../../../templates/Bikes/search.php#L1)
- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Bikes/search.php`](../../../../../templates/Bikes/search.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/BikesController.php:10`](../../../../../src/Controller/BikesController.php#L10)

## Addresses to check

- `search.php`: `/bikes`
- `view.php`: `/bikes/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pb_Pikes["templates Bikes"]:::this
  php_app___Aroot__templates__element["templates element"]
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pb_Pikes
  php_app___Aroot__templates___Pb_Pikes --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pb_Pikes --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
