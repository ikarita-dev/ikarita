---
type: Part
title: "folder parts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python program `parts`](../@root.md) › folder `parts`

# folder `parts`

- Kind: folder
- Code: [`parts/__init__.py`](../../../../parts/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__parts ["folder parts"]
    python_app___Aroot__parts__broken_T2epy["Python file broken.py"]
    python_app___Aroot__parts__clean_T2epy["Python file clean.py"]
    python_app___Aroot__parts__lazy_T2epy["Python file lazy.py"]
    python_app___Aroot__parts__old_T2epy["Python file old.py"]
  end
  python_app___Aroot__parts__broken_T2epy --> python_app___Aroot__parts__clean_T2epy
  python_app___Aroot__parts__broken_T2epy --> python_app___Aroot__parts__lazy_T2epy
  python_app___Aroot__parts__lazy_T2epy --> python_app___Aroot__parts__clean_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `parts/broken.py`](parts/broken~2epy.md) · Has one wrong line. · uses 2, used by 0
- [Python file `parts/old.py`](parts/old~2epy.md) · Uses the words of Python 2. · uses 0, used by 0

### Row 2

- [Python file `parts/clean.py`](parts/clean~2epy.md) · Has no error. · uses 0, used by 2
- [Python file `parts/lazy.py`](parts/lazy~2epy.md) · Uses the newest words of Python. · uses 1, used by 1
