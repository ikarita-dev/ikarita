---
type: Part
title: "folder plugins/Seeds/src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `garden`](../../../../@root.md) › [CakePHP plugins `plugins`](../../../plugins.md) › [folder `plugins/Seeds`](../../+s+eeds.md) › [folder `plugins/Seeds/src`](../src.md) › folder `plugins/Seeds/src/Controller`

# folder `plugins/Seeds/src/Controller`

- Kind: folder
- Code: [`plugins/Seeds/src/Controller/PacketsController.php`](../../../../../../../plugins/Seeds/src/Controller/PacketsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /seeds/packets` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- Page `Packets/index.php` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/templates/Packets/index.php`](../../../../../../../plugins/Seeds/templates/Packets/index.php)

## Uses

- [templates `plugins/Seeds/templates`](../templates.md) · exact · 1 relation of a part inside · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)

## Used by

- [PHP file `plugins/Seeds/src/SeedsPlugin.php`](+s+eeds+p+lugin~2ephp.md) · exact · 1 relation of a part inside · [`plugins/Seeds/src/SeedsPlugin.php:14`](../../../../../../../plugins/Seeds/src/SeedsPlugin.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp["PHP file SeedsPlugin.php"]
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller["folder Controller"]:::this
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]:::outside
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller --> php_app___Aroot__plugins___Ps_Peeds__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp["PHP file SeedsPlugin.php"]:::outside
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]:::outside
  subgraph php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller ["folder Controller"]
    php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp["PHP file PacketsController.php"]
  end
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__templates
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · No description yet. · uses 1, used by 1
