---
type: Part
title: "folder fixed/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `fixed`](../fixed.md) › folder `fixed/app`

# folder `fixed/app`

- Kind: folder
- Code: [`fixed/app/Models/Tree.php`](../../../../fixed/app/Models/Tree.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`fixed/app/Models/Tree.php:5`](../../../../fixed/app/Models/Tree.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app__fixed__app["folder app"]:::this
  php_app__fixed__app --> data_store__database_mysql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app__fixed__app ["folder app"]
    php_app__fixed__app___Pm_Podels["Eloquent models Models"]
  end
  php_app__fixed__app___Pm_Podels --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Eloquent models `fixed/app/Models`](app/+m+odels.md) · No description yet. · uses 1, used by 0
