---
type: Part
title: "Composer package packages/tax"
description: "The tax rules of each country."
x-ikarita-format: "1"
---

[Map](../README.md) › Composer package `packages/tax`

# Composer package `packages/tax`

- Kind: Composer package
- Output: library
- Code: [`packages/tax/composer.json`](../../../packages/tax/composer.json)

## What it does

The `description` in `composer.json`: The tax rules of each country.

## Entry points and pages

None.

## Uses

- [Composer package `packages/money`](packages-money.md) · exact · package dependency, and 1 relation of a part inside · [`packages/tax/composer.json:5`](../../../packages/tax/composer.json#L5)

## Used by

- [Laravel app `apps/admin`](apps-admin.md) · exact · package dependency, and 1 relation of a part inside · [`apps/admin/composer.json:8`](../../../apps/admin/composer.json#L8)

## Neighbours

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website")
  php_app__packages_money("Composer package packages/money · library")
  php_app__packages_tax("Composer package packages/tax · library"):::this
  php_app__apps_admin --> php_app__packages_tax
  php_app__packages_tax --> php_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website"):::outside
  php_app__packages_money("Composer package packages/money · library"):::outside
  subgraph php_app__packages_tax ["Composer package packages/tax · library"]
    php_app__packages_tax__src["folder src"]
  end
  php_app__apps_admin --> php_app__packages_tax__src
  php_app__packages_tax__src --> php_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/tax/src`](packages-tax/src.md) · No description yet. · uses 1, used by 1
