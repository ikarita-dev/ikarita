---
type: Part
title: "Laravel app apps/admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `apps/admin`

# Laravel app `apps/admin`

- Kind: Laravel app
- Output: website
- Code: [`apps/admin/composer.json`](../../../apps/admin/composer.json)
- Tags: `laravel/framework`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Composer package `packages/money`](packages-money.md) · exact · package dependency · [`apps/admin/composer.json:7`](../../../apps/admin/composer.json#L7)
- [Composer package `packages/tax`](packages-tax.md) · exact · package dependency, and 1 relation of a part inside · [`apps/admin/composer.json:8`](../../../apps/admin/composer.json#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website"):::this
  php_app__packages_money("Composer package packages/money · library")
  php_app__packages_tax("Composer package packages/tax · library")
  php_app__apps_admin --> php_app__packages_money
  php_app__apps_admin --> php_app__packages_tax
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  subgraph php_app__apps_admin ["Laravel app apps/admin · website"]
    php_app__apps_admin__app["folder app"]
  end
  php_app__apps_admin__app --> php_app__packages_tax
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `apps/admin/app`](apps-admin/app.md) · No description yet. · uses 1, used by 0
