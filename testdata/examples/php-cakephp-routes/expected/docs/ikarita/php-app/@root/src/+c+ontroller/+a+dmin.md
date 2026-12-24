---
type: Part
title: "folder src/Controller/Admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `garden`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › folder `src/Controller/Admin`

# folder `src/Controller/Admin`

- Kind: folder
- Code: [`src/Controller/Admin/DashboardController.php`](../../../../../../src/Controller/Admin/DashboardController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin` · [PHP file `src/Controller/Admin/DashboardController.php`](+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`src/Controller/Admin/DashboardController.php:10`](../../../../../../src/Controller/Admin/DashboardController.php#L10)
- REST `GET /admin/log/{id}` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`src/Controller/Admin/Logs/EntriesController.php:10`](../../../../../../src/Controller/Admin/Logs/EntriesController.php#L10)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/DashboardController.php`](+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../../../../templates/Admin/Dashboard/index.php)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+a+dmin/+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../../../../templates/Admin/Dashboard/index.php)

## Uses

- [templates `templates`](../../templates.md) · exact · 2 relations of parts inside · [`src/Controller/Admin/DashboardController.php:10`](../../../../../../src/Controller/Admin/DashboardController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 2 relations of parts inside · [`config/routes.php:18`](../../../../../../config/routes.php#L18)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin["folder Admin"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin ["folder Admin"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp["PHP file DashboardController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs["folder Logs"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pd_Pashboard_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Admin/DashboardController.php`](+a+dmin/+d+ashboard+c+ontroller~2ephp.md) · No description yet. · uses 1, used by 1
- [folder `src/Controller/Admin/Logs`](+a+dmin/+l+ogs.md) · No description yet. · uses 1, used by 1
