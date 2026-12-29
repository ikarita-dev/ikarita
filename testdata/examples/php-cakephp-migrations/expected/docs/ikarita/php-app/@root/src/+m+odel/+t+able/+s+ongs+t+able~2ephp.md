---
type: Part
title: "PHP file src/Model/Table/SongsTable.php"
description: "The songs that the choir knows."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `choir`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/SongsTable.php`

# PHP file `src/Model/Table/SongsTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/SongsTable.php`](../../../../../../../src/Model/Table/SongsTable.php)

## What it does

> The songs that the choir knows.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/SongsTable.php:5`](../../../../../../../src/Model/Table/SongsTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 2 relations of parts inside · [`src/Controller/ConcertsController.php:13`](../../../../../../../src/Controller/ConcertsController.php#L13)

## Addresses to check

- `/`, `/concerts/{id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp["PHP file SongsTable.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pongs_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
