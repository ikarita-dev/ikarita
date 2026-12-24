---
type: Part
title: "PHP file src/Model/Table/LoansTable.php"
description: "The table of the loans."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `reading-room`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/LoansTable.php`

# PHP file `src/Model/Table/LoansTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/LoansTable.php`](../../../../../../../src/Model/Table/LoansTable.php)

## What it does

> The table of the loans.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/LoansTable.php:5`](../../../../../../../src/Model/Table/LoansTable.php#L5)
- [PHP file `src/Model/Table/BooksTable.php`](+b+ooks+t+able~2ephp.md) · approximate · `belongsTo Books` · [`src/Model/Table/LoansTable.php:14`](../../../../../../../src/Model/Table/LoansTable.php#L14)

## Used by

- [PHP file `src/Model/Table/BooksTable.php`](+b+ooks+t+able~2ephp.md) · approximate · `hasMany Loans` · [`src/Model/Table/BooksTable.php:14`](../../../../../../../src/Model/Table/BooksTable.php#L14)
- [PHP file `src/Model/Table/MembersTable.php`](+m+embers+t+able~2ephp.md) · approximate · `hasMany Loans` · [`src/Model/Table/MembersTable.php:14`](../../../../../../../src/Model/Table/MembersTable.php#L14)
- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 3 relations of parts inside · [`src/Controller/Admin/ReportsController.php:14`](../../../../../../../src/Controller/Admin/ReportsController.php#L14)
- [folder `src/Service`](../../+s+ervice.md) · approximate · 1 relation of a part inside · [`src/Service/Lender.php:14`](../../../../../../../src/Service/Lender.php#L14)

## Addresses to check

- `/admin/reports`, `/books/{id}`, `/books/{id}/lend`, `/members/{id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp["PHP file BooksTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp["PHP file LoansTable.php"]:::this
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp["PHP file MembersTable.php"]
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
