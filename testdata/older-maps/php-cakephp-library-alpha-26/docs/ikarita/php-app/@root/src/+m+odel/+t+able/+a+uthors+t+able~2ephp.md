---
type: Part
title: "PHP file src/Model/Table/AuthorsTable.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `.`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/AuthorsTable.php`

# PHP file `src/Model/Table/AuthorsTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/AuthorsTable.php`](../../../../../../../src/Model/Table/AuthorsTable.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/AuthorsTable.php:5`](../../../../../../../src/Model/Table/AuthorsTable.php#L5)

## Used by

- [PHP file `src/Model/Table/BooksTable.php`](+b+ooks+t+able~2ephp.md) · approximate · `belongsTo Authors` · [`src/Model/Table/BooksTable.php:14`](../../../../../../../src/Model/Table/BooksTable.php#L14)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp["PHP file AuthorsTable.php"]:::this
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp["PHP file BooksTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
