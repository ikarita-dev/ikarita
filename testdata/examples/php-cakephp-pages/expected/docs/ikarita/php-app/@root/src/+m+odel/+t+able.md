---
type: Part
title: "CakePHP tables src/Model/Table"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Model`](../+m+odel.md) › CakePHP tables `src/Model/Table`

# CakePHP tables `src/Model/Table`

- Kind: CakePHP tables
- Code: [`src/Model/Table/BooksTable.php`](../../../../../../src/Model/Table/BooksTable.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../../../../data-store/database-mysql.md) · exact · 3 relations of parts inside · [`src/Model/Table/BooksTable.php:5`](../../../../../../src/Model/Table/BooksTable.php#L5)

## Used by

- [CakePHP controllers `src/Controller`](../+c+ontroller.md) · approximate · 5 relations of parts inside · [`src/Controller/Admin/ReportsController.php:14`](../../../../../../src/Controller/Admin/ReportsController.php#L14)
- [folder `src/Service`](../+s+ervice.md) · approximate · 1 relation of a part inside · [`src/Service/Lender.php:14`](../../../../../../src/Service/Lender.php#L14)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Pm_Podel___Pt_Pable["CakePHP tables Table"]:::this
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  php_app___Aroot__src___Pm_Podel___Pt_Pable --> data_store__database_mysql
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__src___Pc_Pontroller["CakePHP controllers Controller"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  subgraph php_app___Aroot__src___Pm_Podel___Pt_Pable ["CakePHP tables Table"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp["PHP file BooksTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp["PHP file LoansTable.php"]
    php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp["PHP file MembersTable.php"]
  end
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp --> data_store__database_mysql
  php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pb_Pooks_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  php_app___Aroot__src___Pc_Pontroller -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pm_Pembers_Pt_Pable_T2ephp
  php_app___Aroot__src___Ps_Pervice -.-> php_app___Aroot__src___Pm_Podel___Pt_Pable___Pl_Poans_Pt_Pable_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Model/Table/BooksTable.php`](+t+able/+b+ooks+t+able~2ephp.md) · The table of the books. · uses 2, used by 2
- [PHP file `src/Model/Table/MembersTable.php`](+t+able/+m+embers+t+able~2ephp.md) · The table of the members. · uses 2, used by 1

### Row 2

- [PHP file `src/Model/Table/LoansTable.php`](+t+able/+l+oans+t+able~2ephp.md) · The table of the loans. · uses 2, used by 4
