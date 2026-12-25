---
type: Part
title: "CakePHP controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [folder `src`](../src.md) › CakePHP controllers `src/Controller`

# CakePHP controllers `src/Controller`

- Kind: CakePHP controllers
- Code: [`src/Controller/AppController.php`](../../../../../src/Controller/AppController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:12`](../../../../../src/Controller/DeskController.php#L12)
- REST `ANY /bikes` · [PHP file `src/Controller/BikesController.php`](+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`src/Controller/BikesController.php:10`](../../../../../src/Controller/BikesController.php#L10)
- REST `ANY /bikes/{id}` · [PHP file `src/Controller/BikesController.php`](+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`src/Controller/BikesController.php:16`](../../../../../src/Controller/BikesController.php#L16)
- REST `ANY /export/{table}` · [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:17`](../../../../../src/Controller/DeskController.php#L17)
- REST `ANY /help` · [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`src/Controller/DeskController.php:22`](../../../../../src/Controller/DeskController.php#L22)
- REST `ANY /repairs` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:12`](../../../../../src/Controller/RepairsController.php#L12)
- REST `ANY /repairs/add` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:23`](../../../../../src/Controller/RepairsController.php#L23)
- REST `ANY /repairs/{id}` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:17`](../../../../../src/Controller/RepairsController.php#L17)
- REST `ANY /repairs/{id}/close` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:31`](../../../../../src/Controller/RepairsController.php#L31)
- REST `ANY /repairs/{id}/delete` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`src/Controller/RepairsController.php:38`](../../../../../src/Controller/RepairsController.php#L38)
- REST `ANY /reports/compare/{table}` · [PHP file `src/Controller/ReportsController.php`](+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:34`](../../../../../src/Controller/ReportsController.php#L34)
- REST `ANY /reports/month` · [PHP file `src/Controller/ReportsController.php`](+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:12`](../../../../../src/Controller/ReportsController.php#L12)
- REST `ANY /reports/parts` · [PHP file `src/Controller/ReportsController.php`](+c+ontroller/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/ReportsController.php:23`](../../../../../src/Controller/ReportsController.php#L23)
- Page `Bikes/search.php` · [PHP file `src/Controller/BikesController.php`](+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`templates/Bikes/search.php`](../../../../../templates/Bikes/search.php)
- Page `Bikes/view.php` · [PHP file `src/Controller/BikesController.php`](+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · [`templates/Bikes/view.php`](../../../../../templates/Bikes/view.php)
- Page `Desk/help.php` · [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`templates/Desk/help.php`](../../../../../templates/Desk/help.php)
- Page `Desk/index.php` · [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · [`templates/Desk/index.php`](../../../../../templates/Desk/index.php)
- Page `Repairs/index.php` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`templates/Repairs/index.php`](../../../../../templates/Repairs/index.php)
- Page `Repairs/view.php` · [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · [`templates/Repairs/view.php`](../../../../../templates/Repairs/view.php)

## Uses

- [folder `src/Model`](+m+odel.md) · approximate · 3 relations of parts inside · [`src/Controller/AppController.php:11`](../../../../../src/Controller/AppController.php#L11)
- [folder `src/Service`](+s+ervice.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:5`](../../../../../src/Controller/RepairsController.php#L5)
- [templates `templates`](../templates.md) · exact · 3 relations of parts inside · [`src/Controller/BikesController.php:10`](../../../../../src/Controller/BikesController.php#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 4 relations of parts inside · [`config/routes.php:8`](../../../../../config/routes.php#L8)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]
  php_app___Aroot__src___Ps_Pervice["folder Service"]
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 4 related parts outside and 11 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["CakePHP controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp["PHP file AppController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp["PHP file BikesController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp["PHP file DeskController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp["PHP file RepairsController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pr_Peports_Pc_Pontroller_T2ephp["PHP file ReportsController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pr_Peports_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Ppp_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pikes_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pd_Pesk_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller___Pr_Pepairs_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/AppController.php`](+c+ontroller/+a+pp+c+ontroller~2ephp.md) · No description yet. · uses 1, used by 0
- [PHP file `src/Controller/BikesController.php`](+c+ontroller/+b+ikes+c+ontroller~2ephp.md) · Finds a bike and shows it. · uses 2, used by 1
- [PHP file `src/Controller/DeskController.php`](+c+ontroller/+d+esk+c+ontroller~2ephp.md) · Shows the work of today. · uses 1, used by 1
- [PHP file `src/Controller/RepairsController.php`](+c+ontroller/+r+epairs+c+ontroller~2ephp.md) · Takes a bike in, and gives it back. · uses 3, used by 1
- [PHP file `src/Controller/ReportsController.php`](+c+ontroller/+r+eports+c+ontroller~2ephp.md) · Counts the work of a month. · uses 0, used by 1
