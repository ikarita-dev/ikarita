---
type: Part
title: "PHP file src/Model/Table/ConcertsTable.php"
description: "The concerts, with their day."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `choir`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/ConcertsTable.php`

# PHP file `src/Model/Table/ConcertsTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/ConcertsTable.php`](../../../../../../../src/Model/Table/ConcertsTable.php)

## What it does

> The concerts, with their day.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/ConcertsTable.php:5`](../../../../../../../src/Model/Table/ConcertsTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 1 relation of a part inside · [`src/Controller/ConcertsController.php:12`](../../../../../../../src/Controller/ConcertsController.php#L12)

## Addresses to check

- `/concerts/{id}`, `/concerts/{id}/cancel`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp["PHP file ConcertsTable.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pc_Poncerts_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
