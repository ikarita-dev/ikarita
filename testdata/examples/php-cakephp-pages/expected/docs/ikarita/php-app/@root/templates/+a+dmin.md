---
type: Part
title: "templates templates/Admin"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Admin`

# templates `templates/Admin`

- Kind: templates
- Code: [`templates/Admin/`](../../../../../templates/Admin/)

## What it does

- Files: `2 .php`
- Folders: `Reports, layout`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/ReportsController.php:12`](../../../../../src/Controller/Admin/ReportsController.php#L12)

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

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__templates___Pa_Pdmin ["templates Admin"]
    php_app___Aroot__templates___Pa_Pdmin___Pr_Peports["templates Reports"]
    php_app___Aroot__templates___Pa_Pdmin__layout["templates layout"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates___Pa_Pdmin___Pr_Peports
  php_app___Aroot__templates___Pa_Pdmin___Pr_Peports --> php_app___Aroot__templates___Pa_Pdmin__layout
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/Admin/Reports`](+a+dmin/+r+eports.md) · Templates: files `1 .php`. · uses 1, used by 1

### Row 2

- [templates `templates/Admin/layout`](+a+dmin/layout.md) · Templates: files `1 .php`. · uses 0, used by 1
