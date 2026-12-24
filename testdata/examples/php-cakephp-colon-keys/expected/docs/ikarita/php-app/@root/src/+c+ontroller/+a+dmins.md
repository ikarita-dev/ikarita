---
type: Part
title: "folder src/Controller/Admins"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `market`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › folder `src/Controller/Admins`

# folder `src/Controller/Admins`

- Kind: folder
- Code: [`src/Controller/Admins/StallsController.php`](../../../../../../src/Controller/Admins/StallsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /admins/stalls` · [PHP file `src/Controller/Admins/StallsController.php`](+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:10`](../../../../../../src/Controller/Admins/StallsController.php#L10)
- REST `ANY /admins/stalls/close-all/*` · [PHP file `src/Controller/Admins/StallsController.php`](+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:18`](../../../../../../src/Controller/Admins/StallsController.php#L18)
- REST `ANY /admins/stalls/open/*` · [PHP file `src/Controller/Admins/StallsController.php`](+a+dmins/+s+talls+c+ontroller~2ephp.md) · [`src/Controller/Admins/StallsController.php:14`](../../../../../../src/Controller/Admins/StallsController.php#L14)
- REST `ANY /admins/traders` · [PHP file `src/Controller/Admins/TradersController.php`](+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:10`](../../../../../../src/Controller/Admins/TradersController.php#L10)
- REST `ANY /admins/traders/view/*` · [PHP file `src/Controller/Admins/TradersController.php`](+a+dmins/+t+raders+c+ontroller~2ephp.md) · [`src/Controller/Admins/TradersController.php:14`](../../../../../../src/Controller/Admins/TradersController.php#L14)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 2 relations of parts inside · [`config/routes.php:14`](../../../../../../config/routes.php#L14)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins["folder Admins"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins ["folder Admins"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Ps_Ptalls_Pc_Pontroller_T2ephp["PHP file StallsController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Pt_Praders_Pc_Pontroller_T2ephp["PHP file TradersController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Ps_Ptalls_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmins___Pt_Praders_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Admins/StallsController.php`](+a+dmins/+s+talls+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [PHP file `src/Controller/Admins/TradersController.php`](+a+dmins/+t+raders+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
