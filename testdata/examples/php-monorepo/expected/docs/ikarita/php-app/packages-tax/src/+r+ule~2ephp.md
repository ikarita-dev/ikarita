---
type: Part
title: "PHP file packages/tax/src/Rule.php"
description: "The tax of one country."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Composer package `packages/tax`](../../packages-tax.md) › [folder `packages/tax/src`](../src.md) › PHP file `packages/tax/src/Rule.php`

# PHP file `packages/tax/src/Rule.php`

- Kind: PHP file
- Code: [`packages/tax/src/Rule.php`](../../../../../packages/tax/src/Rule.php)

## What it does

> The tax of one country.

## Entry points and pages

None.

## Uses

- [Composer package `packages/money`](../../packages-money.md) · exact · 1 relation of a part inside · [`packages/tax/src/Rule.php:5`](../../../../../packages/tax/src/Rule.php#L5)

## Used by

- [Laravel app `apps/admin`](../../apps-admin.md) · exact · 1 relation of a part inside · [`apps/admin/app/Http/Controllers/RuleController.php:5`](../../../../../apps/admin/app/Http/Controllers/RuleController.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__apps_admin("Laravel app apps/admin · website"):::outside
  php_app__packages_money("Composer package packages/money · library"):::outside
  php_app__packages_tax__src___Pr_Pule_T2ephp["PHP file Rule.php"]:::this
  php_app__apps_admin --> php_app__packages_tax__src___Pr_Pule_T2ephp
  php_app__packages_tax__src___Pr_Pule_T2ephp --> php_app__packages_money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
