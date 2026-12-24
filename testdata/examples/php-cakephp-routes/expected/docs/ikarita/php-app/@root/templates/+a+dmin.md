---
type: Part
title: "templates templates/Admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Admin`

# templates `templates/Admin`

- Kind: templates
- Code: [`templates/Admin/Dashboard/index.php`](../../../../../templates/Admin/Dashboard/index.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](../src.md) · exact · 2 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../src/Controller/Admin/DashboardController.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pa_Pdmin["templates Admin"]:::this
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__templates___Pa_Pdmin ["templates Admin"]
    php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard["templates Dashboard"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin___Pd_Pashboard
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Admin/Dashboard`](+a+dmin/+d+ashboard.md) · Templates: files `1 .php`. · uses 0, used by 1
