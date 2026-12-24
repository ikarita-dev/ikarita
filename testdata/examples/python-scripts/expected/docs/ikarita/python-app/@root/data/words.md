---
type: Part
title: "folder data/words"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python scripts `.`](../../@root.md) › [folder `data`](../data.md) › folder `data/words`

# folder `data/words`

- Kind: folder
- Code: [`data/words/clean.py`](../../../../../data/words/clean.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python file `model.py`](../model~2epy.md) · exact · 1 relation of a part inside · [`data/words/prepare.py:8`](../../../../../data/words/prepare.py#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__model_T2epy["Python file model.py"]:::outside
  python_app___Aroot__data__words["folder words"]:::this
  python_app___Aroot__data__words --> python_app___Aroot__model_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  python_app___Aroot__model_T2epy["Python file model.py"]:::outside
  subgraph python_app___Aroot__data__words ["folder words"]
    python_app___Aroot__data__words__clean_T2epy["Python file clean.py"]
    python_app___Aroot__data__words__prepare_T2epy["Python file prepare.py"]
  end
  python_app___Aroot__data__words__prepare_T2epy -.-> python_app___Aroot__data__words__clean_T2epy
  python_app___Aroot__data__words__prepare_T2epy --> python_app___Aroot__model_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `data/words/prepare.py`](words/prepare~2epy.md) · Downloads the words and cleans them. · uses 2, used by 0

### Row 2

- [Python file `data/words/clean.py`](words/clean~2epy.md) · No description yet. · uses 0, used by 1
