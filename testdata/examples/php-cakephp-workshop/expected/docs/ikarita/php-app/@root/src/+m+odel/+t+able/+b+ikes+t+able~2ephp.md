---
type: Part
title: "PHP file src/Model/Table/BikesTable.php"
description: "The bikes that the workshop knows."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [CakePHP app `bike-workshop`](../../../../@root.md) › [folder `src`](../../../src.md) › [folder `src/Model`](../../+m+odel.md) › [CakePHP tables `src/Model/Table`](../+t+able.md) › PHP file `src/Model/Table/BikesTable.php`

# PHP file `src/Model/Table/BikesTable.php`

- Kind: PHP file
- Code: [`src/Model/Table/BikesTable.php`](../../../../../../../src/Model/Table/BikesTable.php)

## What it does

> The bikes that the workshop knows.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Model/Table/BikesTable.php:5`](../../../../../../../src/Model/Table/BikesTable.php#L5)
- [PHP file `src/Model/Table/MembersTable.php`](+m+embers+t+able~2ephp.md) · approximate · `belongsTo Owners` · [`src/Model/Table/BikesTable.php:16`](../../../../../../../src/Model/Table/BikesTable.php#L16)
- [PHP file `src/Model/Table/RepairsTable.php`](+r+epairs+t+able~2ephp.md) · approximate · `hasMany Repairs` · [`src/Model/Table/BikesTable.php:17`](../../../../../../../src/Model/Table/BikesTable.php#L17)
- [PHP file `src/Model/Table/SearchTrait.php`](+s+earch+t+rait~2ephp.md) · exact · class `App\Model\Table\SearchTrait` · [`src/Model/Table/BikesTable.php:12`](../../../../../../../src/Model/Table/BikesTable.php#L12)

## Used by

- [CakePHP controllers `src/Controller`](../../+c+ontroller.md) · approximate · 1 relation of a part inside · [`src/Controller/BikesController.php:12`](../../../../../../../src/Controller/BikesController.php#L12)

## Addresses to check

- `/bikes`, `/bikes/{id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp["PHP file BikesTable.php"]:::this
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp["PHP file MembersTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp["PHP file RepairsTable.php"]
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pearch_Pt_Prait_T2ephp["PHP file SearchTrait.php"]
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pr_Pepairs_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp --> php_app___Aroot__src___Pm_Podel___Pt_Pable___Ps_Pearch_Pt_Prait_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pikes_Pt_Pable_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
