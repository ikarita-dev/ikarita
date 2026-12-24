---
type: Part
title: "PHP file src/Model/Table/MembersTable.php"
description: "The table of the members."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `reading-room`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/MembersTable.php`

# PHP file `src/Model/Table/MembersTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/MembersTable.php`](../../../../../../../src/Model/Table/MembersTable.php)

## What it does

> The table of the members.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/MembersTable.php:5`](../../../../../../../src/Model/Table/MembersTable.php#L5)
- [PHP file `src/Model/Table/LoansTable.php`](+l+oans+t+able~2ephp.md) · approximate · `hasMany Loans` · [`src/Model/Table/MembersTable.php:14`](../../../../../../../src/Model/Table/MembersTable.php#L14)

Indirect: 1 more part, through the parts above.

## Used by

- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 1 relation of a part inside · [`src/Controller/MembersController.php:12`](../../../../../../../src/Controller/MembersController.php#L12)

## Addresses to check

- `/members`, `/members/{id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp["PHP file LoansTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp["PHP file MembersTable.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
