---
type: Part
title: "templates templates/Members"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Members`

# templates `templates/Members`

- Kind: templates
- Code: [`templates/Members/`](../../../../../templates/Members/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/element`](element.md) · exact · includes `element/loans.php` · [`templates/Members/view.php:1`](../../../../../templates/Members/view.php#L1)
- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Members/index.php`](../../../../../templates/Members/index.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/MembersController.php:10`](../../../../../src/Controller/MembersController.php#L10)

## Addresses to check

- `index.php`: `/members`
- `view.php`: `/members/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pm_Pembers["templates Members"]:::this
  php_app___Aroot__templates__element["templates element"]
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pm_Pembers
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
