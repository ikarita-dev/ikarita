---
type: Part
title: "Streamlit app apps/admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Streamlit app `apps/admin`

# Streamlit app `apps/admin`

- Kind: Streamlit app
- Output: website
- Code: [`apps/admin/pyproject.toml`](../../../apps/admin/pyproject.toml)
- Tags: `streamlit`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python package `packages/tax`](packages-tax.md) · exact · package dependency, and 1 relation of a part inside · [`apps/admin/pyproject.toml:3`](../../../apps/admin/pyproject.toml#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app__apps_admin("Streamlit app apps/admin · website"):::this
  python_app__packages_tax("Python package packages/tax · library")
  python_app__apps_admin --> python_app__packages_tax
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app__packages_tax("Python package packages/tax · library"):::outside
  subgraph python_app__apps_admin ["Streamlit app apps/admin · website"]
    python_app__apps_admin__main_T2epy["Python file main.py"]
  end
  python_app__apps_admin__main_T2epy --> python_app__packages_tax
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `apps/admin/main.py`](apps-admin/main~2epy.md) · The page where the accountant changes a rate. · uses 1, used by 0
