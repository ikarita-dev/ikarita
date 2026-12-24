---
type: Part
title: "PHP file src/Model/Table/BooksTable.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `.`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/BooksTable.php`

# PHP file `src/Model/Table/BooksTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/BooksTable.php`](../../../../../../../src/Model/Table/BooksTable.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit ee6c927.

The doc comment:

> The books of the library, with their authors and their loans.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/BooksTable.php:5`](../../../../../../../src/Model/Table/BooksTable.php#L5)
- [PHP file `src/Model/Table/AuthorsTable.php`](+a+uthors+t+able~2ephp.md) · approximate · `belongsTo Authors` · [`src/Model/Table/BooksTable.php:14`](../../../../../../../src/Model/Table/BooksTable.php#L14)
- [PHP file `src/Model/Table/LoansTable.php`](+l+oans+t+able~2ephp.md) · approximate · `hasMany OpenLoans` · [`src/Model/Table/BooksTable.php:15`](../../../../../../../src/Model/Table/BooksTable.php#L15)
- [CakePHP plugins `plugins`](../../../plugins.md) · approximate · 1 relation of a part inside · [`src/Model/Table/BooksTable.php:16`](../../../../../../../src/Model/Table/BooksTable.php#L16)

## Used by

- [PHP file `src/Model/Table/LoansTable.php`](+l+oans+t+able~2ephp.md) · approximate · `belongsTo Books` · [`src/Model/Table/LoansTable.php:14`](../../../../../../../src/Model/Table/LoansTable.php#L14)
- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 1 relation of a part inside · [`src/Controller/BooksController.php:14`](../../../../../../../src/Controller/BooksController.php#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp["PHP file AuthorsTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp["PHP file BooksTable.php"]:::this
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp["PHP file LoansTable.php"]
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pa_Puthors_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__plugins
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
