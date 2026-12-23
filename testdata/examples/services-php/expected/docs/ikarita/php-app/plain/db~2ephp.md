---
type: Part
title: "PHP file plain/db.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [PHP website `plain`](../plain.md) › PHP file `plain/db.php`

# PHP file `plain/db.php`

- Kind: PHP file
- Code: [`plain/db.php`](../../../../plain/db.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · package `ext-pdo_mysql` · [`plain/db.php:3`](../../../../plain/db.php#L3)
- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `ext-pgsql` · [`plain/db.php:4`](../../../../plain/db.php#L4)

## Used by

- [PHP file `plain/index.php`](index~2ephp.md) · exact · import · [`plain/index.php:3`](../../../../plain/index.php#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__plain__db_T2ephp["PHP file db.php"]:::this
  php_app__plain__index_T2ephp["PHP file index.php"]
  php_app__plain__db_T2ephp --> data_store__database_mysql
  php_app__plain__db_T2ephp --> data_store__database_postgresql
  php_app__plain__index_T2ephp --> php_app__plain__db_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
