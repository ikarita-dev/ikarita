---
type: Part
title: "Python file data/words/prepare.py"
description: "Downloads the words and cleans them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Python scripts `.`](../../../@root.md) › [folder `data`](../../data.md) › [folder `data/words`](../words.md) › Python file `data/words/prepare.py`

# Python file `data/words/prepare.py`

- Kind: Python file
- Code: [`data/words/prepare.py`](../../../../../../data/words/prepare.py)

## What it does

> Downloads the words and cleans them.

## Entry points and pages

None.

## Uses

- [Python file `data/words/clean.py`](clean~2epy.md) · approximate · `import clean` · [`data/words/prepare.py:7`](../../../../../../data/words/prepare.py#L7)
- [Python file `model.py`](../../model~2epy.md) · exact · import · [`data/words/prepare.py:8`](../../../../../../data/words/prepare.py#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__data__words__clean_T2epy["Python file clean.py"]
  python_app___Aroot__data__words__prepare_T2epy["Python file prepare.py"]:::this
  python_app___Aroot__model_T2epy["Python file model.py"]:::outside
  python_app___Aroot__data__words__prepare_T2epy -.-> python_app___Aroot__data__words__clean_T2epy
  python_app___Aroot__data__words__prepare_T2epy --> python_app___Aroot__model_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
