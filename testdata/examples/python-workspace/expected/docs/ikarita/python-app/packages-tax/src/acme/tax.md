---
type: Part
title: "folder packages/tax/src/acme/tax"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Python package `packages/tax`](../../../packages-tax.md) › [folder `packages/tax/src`](../../src.md) › [folder `packages/tax/src/acme`](../acme.md) › folder `packages/tax/src/acme/tax`

# folder `packages/tax/src/acme/tax`

- Kind: folder
- Code: [`packages/tax/src/acme/tax/rates.py`](../../../../../../packages/tax/src/acme/tax/rates.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python package `packages/money`](../../../packages-money.md) · exact · 1 relation of a part inside · [`packages/tax/src/acme/tax/rates.py:3`](../../../../../../packages/tax/src/acme/tax/rates.py#L3)

## Used by

- [Streamlit app `apps/admin`](../../../apps-admin.md) · exact · 1 relation of a part inside · [`apps/admin/main.py:4`](../../../../../../apps/admin/main.py#L4)

## Neighbours

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  python_app__packages_tax__src__acme__tax["folder tax"]:::this
  python_app__apps_admin --> python_app__packages_tax__src__acme__tax
  python_app__packages_tax__src__acme__tax --> python_app__packages_money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  subgraph python_app__packages_tax__src__acme__tax ["folder tax"]
    python_app__packages_tax__src__acme__tax__rates_T2epy["Python file rates.py"]
    python_app__packages_tax__src__acme__tax__setup_T2epy["Python file setup.py"]
  end
  python_app__apps_admin --> python_app__packages_tax__src__acme__tax__rates_T2epy
  python_app__packages_tax__src__acme__tax__rates_T2epy --> python_app__packages_money
  python_app__packages_tax__src__acme__tax__setup_T2epy --> python_app__packages_tax__src__acme__tax__rates_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `packages/tax/src/acme/tax/setup.py`](tax/setup~2epy.md) · Loads the rates at the start. · uses 1, used by 0

### Row 2

- [Python file `packages/tax/src/acme/tax/rates.py`](tax/rates~2epy.md) · The rates of each country. · uses 1, used by 2
