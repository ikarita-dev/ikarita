---
type: Part
title: "PHP file src/Service/Lender.php"
description: "Lends one book to one member and writes the loan."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Service`](../+s+ervice.md) › PHP file `src/Service/Lender.php`

# PHP file `src/Service/Lender.php`

- Kind: PHP file
- Code: [`src/Service/Lender.php`](../../../../../../src/Service/Lender.php)

## What it does

> Lends one book to one member and writes the loan.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Service/Lender.php:5`](../../../../../../src/Service/Lender.php#L5)
- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Service/Lender.php:14`](../../../../../../src/Service/Lender.php#L14)

## Used by

- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:5`](../../../../../../src/Controller/BooksController.php#L5)

## Addresses to check

- `/books/{id}/lend`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp["PHP file Lender.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice___Pl_Pender_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
