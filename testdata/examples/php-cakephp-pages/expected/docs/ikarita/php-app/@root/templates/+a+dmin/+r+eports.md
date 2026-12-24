---
type: Part
title: "templates templates/Admin/Reports"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [templates `templates`](../../templates.md) › [templates `templates/Admin`](../+a+dmin.md) › templates `templates/Admin/Reports`

# templates `templates/Admin/Reports`

- Kind: templates
- Code: [`templates/Admin/Reports/`](../../../../../../templates/Admin/Reports/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/Admin/layout`](layout.md) · exact · includes `Admin/layout/default.php` · [`templates/Admin/Reports/index.php`](../../../../../../templates/Admin/Reports/index.php)

## Used by

- [folder `src`](../../src.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../../../src/Controller/Admin/ReportsController.php#L12)

## Addresses to check

- `index.php`: `/admin/reports`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pa_Pdmin___Pr_Peports["templates Reports"]:::this
  php_app___Aroot__templates___Pa_Pdmin__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin___Pr_Peports
  php_app___Aroot__templates___Pa_Pdmin___Pr_Peports --> php_app___Aroot__templates___Pa_Pdmin__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
