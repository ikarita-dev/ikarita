---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Python manifests that cannot be read
  - [`broken/pyproject.toml`](../../broken/pyproject.toml)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

6 of 13 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Streamlit app `apps/admin`](python-app/apps-admin.md) · [`apps/admin/pyproject.toml`](../../apps/admin/pyproject.toml)
- [folder `packages/money/src`](python-app/packages-money/src.md) · [`packages/money/src/acme/money/amount.py`](../../packages/money/src/acme/money/amount.py)
- [folder `packages/money/src/acme`](python-app/packages-money/src/acme.md) · [`packages/money/src/acme/money/amount.py`](../../packages/money/src/acme/money/amount.py)
- [folder `packages/tax/src`](python-app/packages-tax/src.md) · [`packages/tax/src/acme/tax/rates.py`](../../packages/tax/src/acme/tax/rates.py)
- [folder `packages/tax/src/acme`](python-app/packages-tax/src/acme.md) · [`packages/tax/src/acme/tax/rates.py`](../../packages/tax/src/acme/tax/rates.py)
- [folder `packages/tax/src/acme/tax`](python-app/packages-tax/src/acme/tax.md) · [`packages/tax/src/acme/tax/rates.py`](../../packages/tax/src/acme/tax/rates.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website")
  python_app__packages_money("Python package packages/money · library")
  python_app__packages_tax("Python package packages/tax · library")
  python_app__apps_admin --> python_app__packages_tax
  python_app__packages_tax --> python_app__packages_money
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Streamlit app `apps/admin`](python-app/apps-admin.md) · website · No description yet. · uses 1, used by 0

### Row 2

- [Python package `packages/money`](python-app/packages-money.md) · library · Amounts and currencies. · uses 0, used by 1
- [Python package `packages/tax`](python-app/packages-tax.md) · library · The tax of each country. · uses 1, used by 1
