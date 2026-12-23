---
type: Part
title: "folder packages/tax/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `packages/tax`](../packages-tax.md) › folder `packages/tax/src`

# folder `packages/tax/src`

- Kind: folder
- Code: [`packages/tax/src/Rule.php`](../../../../packages/tax/src/Rule.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Composer package `packages/money`](../packages-money.md) · exact · 1 relation of a part inside · [`packages/tax/src/Rule.php:5`](../../../../packages/tax/src/Rule.php#L5)

## Used by

- [Laravel app `apps/admin`](../apps-admin.md) · exact · 1 relation of a part inside · [`apps/admin/app/Http/Controllers/RuleController.php:5`](../../../../apps/admin/app/Http/Controllers/RuleController.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website"):::outside
  php_app__packages_money("Composer package packages/money · library"):::outside
  php_app__packages_tax__src["folder src"]:::this
  php_app__apps_admin --> php_app__packages_tax__src
  php_app__packages_tax__src --> php_app__packages_money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website"):::outside
  php_app__packages_money("Composer package packages/money · library"):::outside
  subgraph php_app__packages_tax__src ["folder src"]
    php_app__packages_tax__src___Pr_Pule_T2ephp["PHP file Rule.php"]
  end
  php_app__apps_admin --> php_app__packages_tax__src___Pr_Pule_T2ephp
  php_app__packages_tax__src___Pr_Pule_T2ephp --> php_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `packages/tax/src/Rule.php`](src/+r+ule~2ephp.md) · The tax of one country. · uses 1, used by 1
