---
type: Part
title: "PHP website plain"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › PHP website `plain`

# PHP website `plain`

- Kind: PHP website
- Code: [`plain/index.php`](../../../plain/index.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`plain/db.php:3`](../../../plain/db.php#L3)
- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`plain/db.php:4`](../../../plain/db.php#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app__plain("PHP website plain"):::this
  php_app__plain --> data_store__database_mysql
  php_app__plain --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph php_app__plain ["PHP website plain"]
    php_app__plain__db_T2ephp["PHP file db.php"]
    php_app__plain__index_T2ephp["PHP file index.php"]
  end
  php_app__plain__db_T2ephp --> data_store__database_mysql
  php_app__plain__db_T2ephp --> data_store__database_postgresql
  php_app__plain__index_T2ephp --> php_app__plain__db_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `plain/index.php`](plain/index~2ephp.md) · No description yet. · uses 1, used by 0

### Row 2

- [PHP file `plain/db.php`](plain/db~2ephp.md) · No description yet. · uses 2, used by 1
