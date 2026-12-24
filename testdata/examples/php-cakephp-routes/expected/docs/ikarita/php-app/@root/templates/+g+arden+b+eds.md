---
type: Part
title: "templates templates/GardenBeds"
description: "Templates: files `4 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/GardenBeds`

# templates `templates/GardenBeds`

- Kind: templates
- Code: [`templates/GardenBeds/`](../../../../../templates/GardenBeds/)

## What it does

- Files: `4 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/GardenBeds/edit.php`](../../../../../templates/GardenBeds/edit.php)

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/GardenBedsController.php:15`](../../../../../src/Controller/GardenBedsController.php#L15)

## Addresses to check

- `edit.php`: approximate: `/garden-beds/edit/*`
- `form.php`: `/garden-beds/edit/*`
- `index.php`: `/garden-beds`
- `view_all.php`: `/garden-beds/view-all/*`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pg_Parden_Pb_Peds["templates GardenBeds"]:::this
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pg_Parden_Pb_Peds
  php_app___Aroot__templates___Pg_Parden_Pb_Peds --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
