---
type: Part
title: "PHP file src/Model/Table/RepairsTable.php"
description: "The repairs, open and closed."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `bike-workshop`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/RepairsTable.php`

# PHP file `src/Model/Table/RepairsTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/RepairsTable.php`](../../../../../../../src/Model/Table/RepairsTable.php)

## What it does

> The repairs, open and closed.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/RepairsTable.php:6`](../../../../../../../src/Model/Table/RepairsTable.php#L6)

## Used by

- [PHP file `src/Model/Table/BikesTable.php`](+b+ikes+t+able~2ephp.md) · approximate · `hasMany Repairs` · [`src/Model/Table/BikesTable.php:17`](../../../../../../../src/Model/Table/BikesTable.php#L17)
- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 1 relation of a part inside · [`src/Controller/RepairsController.php:19`](../../../../../../../src/Controller/RepairsController.php#L19)
- [folder `src/Service`](../../+s+ervice.md) · approximate · 1 relation of a part inside · [`src/Service/RepairClose.php:17`](../../../../../../../src/Service/RepairClose.php#L17)

## Addresses to check

- `/`, `/repairs/add`, `/repairs/{id}`, `/repairs/{id}/close`, `/repairs/{id}/delete`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp["PHP file BikesTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp["PHP file RepairsTable.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
