---
type: Part
title: "Python package packages/tax"
description: "The tax of each country."
x-ikarita-format: "1"
---

[Map](../README.md) › Python package `packages/tax`

# Python package `packages/tax`

- Kind: Python package
- Output: library
- Code: [`packages/tax/setup.py`](../../../packages/tax/setup.py)

## What it does

The `description` in `setup.py`: The tax of each country.

Not on the map: 1 configuration file.

## Entry points and pages

None.

## Uses

- [Python package `packages/money`](packages-money.md) · exact · package dependency, and 1 relation of a part inside · [`packages/tax/setup.py:3`](../../../packages/tax/setup.py#L3)

## Used by

- [Streamlit app `apps/admin`](apps-admin.md) · exact · package dependency, and 1 relation of a part inside · [`apps/admin/pyproject.toml:3`](../../../apps/admin/pyproject.toml#L3)

## Neighbours

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website")
  python_app__packages_money("Python package packages/money · library")
  python_app__packages_tax("Python package packages/tax · library"):::this
  python_app__apps_admin --> python_app__packages_tax
  python_app__packages_tax --> python_app__packages_money
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  subgraph python_app__packages_tax ["Python package packages/tax · library"]
    python_app__packages_tax__src["folder src"]
  end
  python_app__apps_admin --> python_app__packages_tax__src
  python_app__packages_tax__src --> python_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/tax/src`](packages-tax/src.md) · No description yet. · uses 1, used by 1
