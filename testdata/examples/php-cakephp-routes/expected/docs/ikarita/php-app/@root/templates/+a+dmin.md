---
type: Part
title: "templates templates/Admin"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Admin`

# templates `templates/Admin`

- Kind: templates
- Code: [`templates/Admin/`](../../../../../templates/Admin/)

## What it does

- Files: `1 .php`
- Folders: `Dashboard`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](layout.md) · exact · 1 relation of a part inside · [`templates/Admin/Dashboard/index.php`](../../../../../templates/Admin/Dashboard/index.php)

## Used by

- [folder `src`](../src.md) · exact · 2 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../src/Controller/Admin/DashboardController.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pa_Pdmin["templates Admin"]:::this
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin
  php_app___Aroot__templates___Pa_Pdmin --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates__layout["templates layout"]:::outside
  subgraph php_app___Aroot__templates___Pa_Pdmin ["templates Admin"]
    php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard["templates Dashboard"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard
  php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard --> php_app___Aroot__templates__layout
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Admin/Dashboard`](+a+dmin/+d+ashboard.md) · Templates: files `1 .php`. · uses 1, used by 1
