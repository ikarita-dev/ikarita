---
type: Part
title: "folder plugins/Seeds/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [CakePHP plugins `plugins`](../../plugins.md) › [folder `plugins/Seeds`](../+s+eeds.md) › folder `plugins/Seeds/src`

# folder `plugins/Seeds/src`

- Kind: folder
- Code: [`plugins/Seeds/src/Command/SortCommand.php`](../../../../../../plugins/Seeds/src/Command/SortCommand.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /seeds/packets` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- CLI `sort` · [PHP file `plugins/Seeds/src/Command/SortCommand.php`](src/+c+ommand/+s+ort+c+ommand~2ephp.md) · [`plugins/Seeds/src/Command/SortCommand.php:8`](../../../../../../plugins/Seeds/src/Command/SortCommand.php#L8)
- Page `Packets/index.php` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/templates/Packets/index.php`](../../../../../../plugins/Seeds/templates/Packets/index.php)

## Uses

- [templates `plugins/Seeds/templates`](templates.md) · exact · 1 relation of a part inside · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src["folder src"]:::this
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]
  php_app___Aroot__plugins___Ps_Peeds__src --> php_app___Aroot__plugins___Ps_Peeds__templates
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]:::outside
  subgraph php_app___Aroot__plugins___Ps_Peeds__src ["folder src"]
    php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp["PHP file SeedsPlugin.php"]
    php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pommand["folder Command"]
    php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller["folder Controller"]
  end
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller --> php_app___Aroot__plugins___Ps_Peeds__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `plugins/Seeds/src/SeedsPlugin.php`](src/+s+eeds+p+lugin~2ephp.md) · No description yet. · uses 1, used by 0
- [folder `plugins/Seeds/src/Command`](src/+c+ommand.md) · No description yet. · uses 0, used by 0

### Row 2

- [folder `plugins/Seeds/src/Controller`](src/+c+ontroller.md) · No description yet. · uses 1, used by 1
