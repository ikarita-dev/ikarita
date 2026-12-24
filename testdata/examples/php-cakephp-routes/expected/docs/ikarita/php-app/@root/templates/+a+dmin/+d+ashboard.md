---
type: Part
title: "templates templates/Admin/Dashboard"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [templates `templates`](../../templates.md) › [templates `templates/Admin`](../+a+dmin.md) › templates `templates/Admin/Dashboard`

# templates `templates/Admin/Dashboard`

- Kind: templates
- Code: [`templates/Admin/Dashboard/`](../../../../../../templates/Admin/Dashboard/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](../layout.md) · exact · includes `layout/default.php` · [`templates/Admin/Dashboard/index.php`](../../../../../../templates/Admin/Dashboard/index.php)

## Used by

- [folder `src`](../../src.md) · exact · 2 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../../src/Controller/Admin/DashboardController.php#L10)

## Addresses to check

- `index.php`: `/admin`, `/admin/log/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard["templates Dashboard"]:::this
  php_app___Aroot__templates__layout["templates layout"]:::outside
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard
  php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
