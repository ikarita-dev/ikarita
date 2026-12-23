---
type: Part
title: "Composer package packages/money"
description: "Amounts of money with their currency."
x-ikarita-format: "1"
---

[Map](../README.md) › Composer package `packages/money`

# Composer package `packages/money`

- Kind: Composer package
- Output: library
- Code: [`packages/money/composer.json`](../../../packages/money/composer.json)

## What it does

The `description` in `composer.json`: Amounts of money with their currency.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Laravel app `apps/admin`](apps-admin.md) · exact · package dependency · [`apps/admin/composer.json:7`](../../../apps/admin/composer.json#L7)
- [Composer package `packages/tax`](packages-tax.md) · exact · package dependency, and 1 relation of a part inside · [`packages/tax/composer.json:5`](../../../packages/tax/composer.json#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website")
  php_app__packages_money("Composer package packages/money · library"):::this
  php_app__packages_tax("Composer package packages/tax · library")
  php_app__apps_admin --> php_app__packages_money
  php_app__packages_tax --> php_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  subgraph php_app__packages_money ["Composer package packages/money · library"]
    php_app__packages_money__src["folder src"]
  end
  php_app__packages_tax --> php_app__packages_money__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/money/src`](packages-money/src.md) · No description yet. · uses 0, used by 1
