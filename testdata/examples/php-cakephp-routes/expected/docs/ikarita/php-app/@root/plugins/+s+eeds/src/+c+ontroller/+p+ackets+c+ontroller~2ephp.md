---
type: Part
title: "PHP file plugins/Seeds/src/Controller/PacketsController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [CakePHP app `garden`](../../../../../@root.md) › [CakePHP plugins `plugins`](../../../../plugins.md) › [folder `plugins/Seeds`](../../../+s+eeds.md) › [folder `plugins/Seeds/src`](../../src.md) › [folder `plugins/Seeds/src/Controller`](../+c+ontroller.md) › PHP file `plugins/Seeds/src/Controller/PacketsController.php`

# PHP file `plugins/Seeds/src/Controller/PacketsController.php`

- Kind: PHP file
- Code: [`plugins/Seeds/src/Controller/PacketsController.php`](../../../../../../../../plugins/Seeds/src/Controller/PacketsController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `ANY /seeds/packets` · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- Page `Packets/index.php` · [`plugins/Seeds/templates/Packets/index.php`](../../../../../../../../plugins/Seeds/templates/Packets/index.php)

## Uses

- [templates `plugins/Seeds/templates`](../../templates.md) · exact · 1 relation of a part inside · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)

## Used by

- [PHP file `plugins/Seeds/src/SeedsPlugin.php`](../+s+eeds+p+lugin~2ephp.md) · exact · runs `ANY /seeds/packets` · [`plugins/Seeds/src/SeedsPlugin.php:14`](../../../../../../../../plugins/Seeds/src/SeedsPlugin.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp["PHP file PacketsController.php"]:::this
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp["PHP file SeedsPlugin.php"]:::outside
  php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]:::outside
  php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__templates
  php_app___Aroot__plugins___Ps_Peeds__src___Ps_Peeds_Pp_Plugin_T2ephp --> php_app___Aroot__plugins___Ps_Peeds__src___Pc_Pontroller___Pp_Packets_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
