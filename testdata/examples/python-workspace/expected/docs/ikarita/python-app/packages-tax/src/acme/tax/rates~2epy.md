---
type: Part
title: "Python file packages/tax/src/acme/tax/rates.py"
description: "The rates of each country."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Python package `packages/tax`](../../../../packages-tax.md) › [folder `packages/tax/src`](../../../src.md) › [folder `packages/tax/src/acme`](../../acme.md) › [folder `packages/tax/src/acme/tax`](../tax.md) › Python file `packages/tax/src/acme/tax/rates.py`

# Python file `packages/tax/src/acme/tax/rates.py`

- Kind: Python file
- Code: [`packages/tax/src/acme/tax/rates.py`](../../../../../../../packages/tax/src/acme/tax/rates.py)

## What it does

> The rates of each country.

## Entry points and pages

None.

## Uses

- [Python package `packages/money`](../../../../packages-money.md) · exact · 1 relation of a part inside · [`packages/tax/src/acme/tax/rates.py:3`](../../../../../../../packages/tax/src/acme/tax/rates.py#L3)

## Used by

- [Streamlit app `apps/admin`](../../../../apps-admin.md) · exact · 1 relation of a part inside · [`apps/admin/main.py:4`](../../../../../../../apps/admin/main.py#L4)
- [Python file `packages/tax/src/acme/tax/setup.py`](setup~2epy.md) · exact · import · [`packages/tax/src/acme/tax/setup.py:3`](../../../../../../../packages/tax/src/acme/tax/setup.py#L3)

## Neighbours

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::outside
  python_app__packages_money("Python package packages/money · library"):::outside
  python_app__packages_tax__src__acme__tax__rates_T2epy["Python file rates.py"]:::this
  python_app__packages_tax__src__acme__tax__setup_T2epy["Python file setup.py"]
  python_app__apps_admin --> python_app__packages_tax__src__acme__tax__rates_T2epy
  python_app__packages_tax__src__acme__tax__rates_T2epy --> python_app__packages_money
  python_app__packages_tax__src__acme__tax__setup_T2epy --> python_app__packages_tax__src__acme__tax__rates_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
