---
type: Part
title: "folder src/Controller/Admin/Logs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `garden`](../../../../@root.md) › [folder `src`](../../../src.md) › [CakePHP controllers `src/Controller`](../../+c+ontroller.md) › [folder `src/Controller/Admin`](../+a+dmin.md) › folder `src/Controller/Admin/Logs`

# folder `src/Controller/Admin/Logs`

- Kind: folder
- Code: [`src/Controller/Admin/Logs/EntriesController.php`](../../../../../../../src/Controller/Admin/Logs/EntriesController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin/log/{id}` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`src/Controller/Admin/Logs/EntriesController.php:10`](../../../../../../../src/Controller/Admin/Logs/EntriesController.php#L10)
- Page `Admin/Dashboard/index.php` · [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+l+ogs/+e+ntries+c+ontroller~2ephp.md) · [`templates/Admin/Dashboard/index.php`](../../../../../../../templates/Admin/Dashboard/index.php)

## Uses

- [templates `templates`](../../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/Admin/Logs/EntriesController.php:12`](../../../../../../../src/Controller/Admin/Logs/EntriesController.php#L12)

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:21`](../../../../../../../config/routes.php#L21)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs["folder Logs"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs ["folder Logs"]
    php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp["PHP file EntriesController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pa_Pdmin___Pl_Pogs___Pe_Pntries_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Admin/Logs/EntriesController.php`](+l+ogs/+e+ntries+c+ontroller~2ephp.md) · No description yet. · uses 1, used by 1
