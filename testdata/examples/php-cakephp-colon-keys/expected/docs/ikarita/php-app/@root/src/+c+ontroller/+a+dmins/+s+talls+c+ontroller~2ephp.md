---
type: Part
title: "PHP file src/Controller/Admins/StallsController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `market`](../../../../@root.md) › [folder `src`](../../../src.md) › [CakePHP controllers `src/Controller`](../../+c+ontroller.md) › [folder `src/Controller/Admins`](../+a+dmins.md) › PHP file `src/Controller/Admins/StallsController.php`

# PHP file `src/Controller/Admins/StallsController.php`

- Kind: PHP file
- Code: [`src/Controller/Admins/StallsController.php`](../../../../../../../src/Controller/Admins/StallsController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `ANY /admins/stalls` · [`src/Controller/Admins/StallsController.php:10`](../../../../../../../src/Controller/Admins/StallsController.php#L10)
- REST `ANY /admins/stalls/close-all/*` · [`src/Controller/Admins/StallsController.php:18`](../../../../../../../src/Controller/Admins/StallsController.php#L18)
- REST `ANY /admins/stalls/open/*` · [`src/Controller/Admins/StallsController.php:14`](../../../../../../../src/Controller/Admins/StallsController.php#L14)

## Uses

None.

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:14`](../../../../../../../config/routes.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Ps_Ptalls_Pc_Pontroller_T2ephp["PHP file StallsController.php"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Ps_Ptalls_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
