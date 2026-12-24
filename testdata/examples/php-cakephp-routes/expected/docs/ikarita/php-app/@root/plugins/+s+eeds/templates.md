---
type: Part
title: "templates plugins/Seeds/templates"
description: "Templates: files `0`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [CakePHP plugins `plugins`](../../plugins.md) › [folder `plugins/Seeds`](../+s+eeds.md) › templates `plugins/Seeds/templates`

# templates `plugins/Seeds/templates`

- Kind: templates
- Code: [`plugins/Seeds/templates/`](../../../../../../plugins/Seeds/templates/)

## What it does

- Files: `0`
- Folders: `Packets`

## Entry points and pages

None.

## Uses

- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`plugins/Seeds/templates/Packets/index.php`](../../../../../../plugins/Seeds/templates/Packets/index.php)

## Used by

- [folder `plugins/Seeds/src`](src.md) · exact · 1 relation of a part inside · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src["folder src"]
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__plugins___Ps_Peeds__src --> php_app___Aroot__plugins___Ps_Peeds__templates
  php_app___Aroot__plugins___Ps_Peeds__templates --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src["folder src"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__plugins___Ps_Peeds__templates ["templates templates"]
    php_app___Aroot__plugins___Ps_Peeds__templates___Pp_Packets["templates Packets"]
  end
  php_app___Aroot__plugins___Ps_Peeds__src --> php_app___Aroot__plugins___Ps_Peeds__templates___Pp_Packets
  php_app___Aroot__plugins___Ps_Peeds__templates___Pp_Packets --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `plugins/Seeds/templates/Packets`](templates/+p+ackets.md) · Templates: files `0`. · uses 1, used by 1
