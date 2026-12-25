---
type: Part
title: "templates templates/Repairs"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Repairs`

# templates `templates/Repairs`

- Kind: templates
- Code: [`templates/Repairs/`](../../../../../templates/Repairs/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Repairs/index.php`](../../../../../templates/Repairs/index.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:12`](../../../../../src/Controller/RepairsController.php#L12)

## Addresses to check

- `index.php`: `/repairs`
- `view.php`: `/repairs/{id}`, `/repairs/{id}/close`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pr_Pepairs["templates Repairs"]:::this
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pr_Pepairs
  php_app___Aroot__templates___Pr_Pepairs --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
