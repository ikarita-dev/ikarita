---
type: Part
title: "folder lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python notebooks `.`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/__init__.py`](../../../../lib/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [notebook `01_count_birds.ipynb`](01_count_birds~2eipynb.md) · exact · 1 relation of a part inside · [`01_count_birds.ipynb:19`](../../../../01_count_birds.ipynb#L19)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__lib["folder lib"]:::this
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb["notebook 01_count_birds.ipynb"]
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb --> python_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb["notebook 01_count_birds.ipynb"]:::outside
  subgraph python_app___Aroot__lib ["folder lib"]
    python_app___Aroot__lib__clean_T2epy["Python file clean.py"]
  end
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb --> python_app___Aroot__lib__clean_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `lib/clean.py`](lib/clean~2epy.md) · Cleans the table of the birds. · uses 0, used by 1
