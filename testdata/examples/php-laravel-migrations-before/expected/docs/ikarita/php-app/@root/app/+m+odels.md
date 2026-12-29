---
type: Part
title: "Eloquent models app/Models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `garden`](../../@root.md) › [folder `app`](../app.md) › Eloquent models `app/Models`

# Eloquent models `app/Models`

- Kind: Eloquent models
- Code: [`app/Models/Bed.php`](../../../../../app/Models/Bed.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`app/Models/Bed.php:5`](../../../../../app/Models/Bed.php#L5)

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/BedController.php:5`](../../../../../app/Http/Controllers/BedController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::this
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pm_Podels --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  subgraph php_app___Aroot__app___Pm_Podels ["Eloquent models Models"]
    php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp["PHP file Bed.php"]
    php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp["PHP file Harvest.php"]
  end
  php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Models/Bed.php`](+m+odels/+b+ed~2ephp.md) · One bed of the garden, with its number. · uses 1, used by 1
- [PHP file `app/Models/Harvest.php`](+m+odels/+h+arvest~2ephp.md) · What a person took from a bed on one day. · uses 1, used by 1
