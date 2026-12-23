---
type: Part
title: "folder apps/admin/app/Http"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `apps/admin`](../../apps-admin.md) › [folder `apps/admin/app`](../app.md) › folder `apps/admin/app/Http`

# folder `apps/admin/app/Http`

- Kind: folder
- Code: [`apps/admin/app/Http/Controllers/RuleController.php`](../../../../../apps/admin/app/Http/Controllers/RuleController.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Composer package `packages/tax`](../../packages-tax.md) · exact · 1 relation of a part inside · [`apps/admin/app/Http/Controllers/RuleController.php:5`](../../../../../apps/admin/app/Http/Controllers/RuleController.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  php_app__apps_admin__app___Ph_Pttp["folder Http"]:::this
  php_app__apps_admin__app___Ph_Pttp --> php_app__packages_tax
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  subgraph php_app__apps_admin__app___Ph_Pttp ["folder Http"]
    php_app__apps_admin__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]
  end
  php_app__apps_admin__app___Ph_Pttp___Pc_Pontrollers --> php_app__packages_tax
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Laravel controllers `apps/admin/app/Http/Controllers`](+h+ttp/+c+ontrollers.md) · No description yet. · uses 1, used by 0
