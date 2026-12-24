---
type: Part
title: "folder packages/money/src/acme/money"
description: "Adds amounts of one currency."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Python package `packages/money`](../../../packages-money.md) › [folder `packages/money/src`](../../src.md) › [folder `packages/money/src/acme`](../acme.md) › folder `packages/money/src/acme/money`

# folder `packages/money/src/acme/money`

- Kind: folder
- Code: [`packages/money/src/acme/money/__init__.py`](../../../../../../packages/money/src/acme/money/__init__.py)

## What it does

> Adds amounts of one currency.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python package `packages/tax`](../../../packages-tax.md) · exact · 1 relation of a part inside · [`packages/tax/src/acme/tax/rates.py:3`](../../../../../../packages/tax/src/acme/tax/rates.py#L3)

## Neighbours

```mermaid
flowchart TB
  python_app__packages_tax("Python package packages/tax · library"):::outside
  python_app__packages_money__src__acme__money["folder money"]:::this
  python_app__packages_tax --> python_app__packages_money__src__acme__money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app__packages_tax("Python package packages/tax · library"):::outside
  subgraph python_app__packages_money__src__acme__money ["folder money"]
    python_app__packages_money__src__acme__money__amount_T2epy["Python file amount.py"]
  end
  python_app__packages_tax --> python_app__packages_money__src__acme__money__amount_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `packages/money/src/acme/money/amount.py`](money/amount~2epy.md) · A sum of money in one currency. · uses 0, used by 1
