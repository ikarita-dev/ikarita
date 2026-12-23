---
type: Part
title: "Eloquent models chosen/app/Models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `chosen`](../../chosen.md) › [folder `chosen/app`](../app.md) › Eloquent models `chosen/app/Models`

# Eloquent models `chosen/app/Models`

- Kind: Eloquent models
- Code: [`chosen/app/Models/Bill.php`](../../../../../chosen/app/Models/Bill.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`chosen/app/Models/Bill.php:5`](../../../../../chosen/app/Models/Bill.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__chosen__app___Pm_Podels["Eloquent models Models"]:::this
  php_app__chosen__app___Pm_Podels --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph php_app__chosen__app___Pm_Podels ["Eloquent models Models"]
    php_app__chosen__app___Pm_Podels___Pb_Pill_T2ephp["PHP file Bill.php"]
  end
  php_app__chosen__app___Pm_Podels___Pb_Pill_T2ephp --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `chosen/app/Models/Bill.php`](+m+odels/+b+ill~2ephp.md) · No description yet. · uses 1, used by 0
