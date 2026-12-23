---
type: Part
title: "folder data"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python scripts `.`](../@root.md) › folder `data`

# folder `data`

- Kind: folder
- Code: [`data/words/clean.py`](../../../../data/words/clean.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python file `model.py`](model~2epy.md) · exact · 1 relation of a part inside · [`data/words/prepare.py:8`](../../../../data/words/prepare.py#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__model_T2epy["Python file model.py"]
  python_app___Aroot__data["folder data"]:::this
  python_app___Aroot__data --> python_app___Aroot__model_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot__model_T2epy["Python file model.py"]:::outside
  subgraph python_app___Aroot__data ["folder data"]
    python_app___Aroot__data__words["folder words"]
  end
  python_app___Aroot__data__words --> python_app___Aroot__model_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `data/words`](data/words.md) · No description yet. · uses 1, used by 0
