---
type: Part
title: "PHP file src/Service/RepairClose.php"
description: "Closes a repair and writes its bill."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `bike-workshop`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Service`](../+s+ervice.md) › PHP file `src/Service/RepairClose.php`

# PHP file `src/Service/RepairClose.php`

- Kind: PHP file
- Code: [`src/Service/RepairClose.php`](../../../../../../src/Service/RepairClose.php)

## What it does

> Closes a repair and writes its bill.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · package `cakephp/cakephp` · [`src/Service/RepairClose.php:5`](../../../../../../src/Service/RepairClose.php#L5)
- [folder `src/Model`](../+m+odel.md) · approximate · 1 relation of a part inside · [`src/Service/RepairClose.php:17`](../../../../../../src/Service/RepairClose.php#L17)

## Used by

- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · exact · 1 relation of a part inside · [`src/Controller/RepairsController.php:5`](../../../../../../src/Controller/RepairsController.php#L5)

## Addresses to check

- `/repairs/{id}/close`

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp["PHP file RepairClose.php"]:::this
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller --> php_app___Aroot__src___Ps_Pervice___Pr_Pepair_Pc_Plose_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
