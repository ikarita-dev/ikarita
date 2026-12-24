---
type: Part
title: "folder packages/tax/src/acme"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python package `packages/tax`](../../packages-tax.md) › [folder `packages/tax/src`](../src.md) › folder `packages/tax/src/acme`

# folder `packages/tax/src/acme`

- Kind: folder
- Code: [`packages/tax/src/acme/tax/rates.py`](../../../../../packages/tax/src/acme/tax/rates.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python package `packages/money`](../../packages-money.md) · exact · 1 relation of a part inside · [`packages/tax/src/acme/tax/rates.py:3`](../../../../../packages/tax/src/acme/tax/rates.py#L3)

## Used by

- [Streamlit app `apps/admin`](../../apps-admin.md) · exact · 1 relation of a part inside · [`apps/admin/main.py:4`](../../../../../apps/admin/main.py#L4)

## Neighbours

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  python_app__packages_tax__src__acme["folder acme"]:::this
  python_app__apps_admin --> python_app__packages_tax__src__acme
  python_app__packages_tax__src__acme --> python_app__packages_money
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  subgraph python_app__packages_tax__src__acme ["folder acme"]
    python_app__packages_tax__src__acme__tax["folder tax"]
  end
  python_app__apps_admin --> python_app__packages_tax__src__acme__tax
  python_app__packages_tax__src__acme__tax --> python_app__packages_money
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/tax/src/acme/tax`](acme/tax.md) · No description yet. · uses 1, used by 1
