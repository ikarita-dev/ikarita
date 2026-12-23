---
type: Part
title: "Python package packages/money"
description: "Amounts and currencies."
x-ikarita-format: "1"
---

[Map](../README.md) › Python package `packages/money`

# Python package `packages/money`

- Kind: Python package
- Output: library
- Code: [`packages/money/pyproject.toml`](../../../packages/money/pyproject.toml)

## What it does

The `description` in `pyproject.toml`: Amounts and currencies.

The doc comment:

> Adds amounts of one currency.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python package `packages/tax`](packages-tax.md) · exact · package dependency, and 1 relation of a part inside · [`packages/tax/setup.py:3`](../../../packages/tax/setup.py#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app__packages_money("Python package packages/money · library"):::this
  python_app__packages_tax("Python package packages/tax · library")
  python_app__packages_tax --> python_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app__packages_tax("Python package packages/tax · library"):::outside
  subgraph python_app__packages_money ["Python package packages/money · library"]
    python_app__packages_money__src["folder src"]
  end
  python_app__packages_tax --> python_app__packages_money__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/money/src`](packages-money/src.md) · No description yet. · uses 0, used by 1
