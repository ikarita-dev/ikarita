---
type: Part
title: "templates templates/Desk"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Desk`

# templates `templates/Desk`

- Kind: templates
- Code: [`templates/Desk/`](../../../../../templates/Desk/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Desk/help.php`](../../../../../templates/Desk/help.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/DeskController.php:12`](../../../../../src/Controller/DeskController.php#L12)

## Addresses to check

- `help.php`: `/help`
- `index.php`: `/`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pd_Pesk["templates Desk"]:::this
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pd_Pesk
  php_app___Aroot__templates___Pd_Pesk --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
