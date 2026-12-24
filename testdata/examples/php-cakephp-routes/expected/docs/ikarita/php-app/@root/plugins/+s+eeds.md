---
type: Part
title: "folder plugins/Seeds"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [CakePHP plugins `plugins`](../plugins.md) › folder `plugins/Seeds`

# folder `plugins/Seeds`

- Kind: folder
- Code: [`plugins/Seeds/src/Command/SortCommand.php`](../../../../../plugins/Seeds/src/Command/SortCommand.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /seeds/packets` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- CLI `sort` · [PHP file `plugins/Seeds/src/Command/SortCommand.php`](+s+eeds/src/+c+ommand/+s+ort+c+ommand~2ephp.md) · [`plugins/Seeds/src/Command/SortCommand.php:8`](../../../../../plugins/Seeds/src/Command/SortCommand.php#L8)
- Page `Packets/index.php` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/templates/Packets/index.php`](../../../../../plugins/Seeds/templates/Packets/index.php)

## Uses

- [templates `templates`](../templates.md) · exact · 1 relation of a part inside · [`plugins/Seeds/templates/Packets/index.php`](../../../../../plugins/Seeds/templates/Packets/index.php)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds["folder Seeds"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__plugins___Ps_Peeds --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__plugins___Ps_Peeds ["folder Seeds"]
    php_app___Aroot__plugins___Ps_Peeds__src["folder src"]
    php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]
  end
  php_app___Aroot__plugins___Ps_Peeds__src --> php_app___Aroot__plugins___Ps_Peeds__templates
  php_app___Aroot__plugins___Ps_Peeds__templates --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `plugins/Seeds/src`](+s+eeds/src.md) · No description yet. · uses 1, used by 0

### Row 2

- [templates `plugins/Seeds/templates`](+s+eeds/templates.md) · Templates: files `0`. · uses 1, used by 1
