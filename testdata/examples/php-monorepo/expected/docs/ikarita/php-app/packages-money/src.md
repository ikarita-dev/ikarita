---
type: Part
title: "folder packages/money/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `packages/money`](../packages-money.md) › folder `packages/money/src`

# folder `packages/money/src`

- Kind: folder
- Code: [`packages/money/src/Amount.php`](../../../../packages/money/src/Amount.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Composer package `packages/tax`](../packages-tax.md) · exact · 1 relation of a part inside · [`packages/tax/src/Rule.php:5`](../../../../packages/tax/src/Rule.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  php_app__packages_money__src["folder src"]:::this
  php_app__packages_tax --> php_app__packages_money__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app__packages_tax("Composer package packages/tax · library"):::outside
  subgraph php_app__packages_money__src ["folder src"]
    php_app__packages_money__src___Pa_Pmount_T2ephp["PHP file Amount.php"]
  end
  php_app__packages_tax --> php_app__packages_money__src___Pa_Pmount_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `packages/money/src/Amount.php`](src/+a+mount~2ephp.md) · An amount with its currency. · uses 0, used by 1
