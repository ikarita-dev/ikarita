---
type: Part
title: "Python scripts ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python scripts `.`

# Python scripts `.`

- Kind: Python scripts
- Output: binary
- Code: [`data/words/clean.py`](../../../data/words/clean.py)
- Tags: `torch`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [experiment tracking `Weights & Biases`](../outside-service/service-weights-and-biases.md) · exact · 1 relation of a part inside · [`train.py:4`](../../../train.py#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("Python scripts . · binary"):::this
  outside_service__service_weights_and_biases[/"experiment tracking Weights #38; Biases"/]
  python_app___Aroot --> outside_service__service_weights_and_biases
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  outside_service__service_weights_and_biases[/"experiment tracking Weights #38; Biases"/]:::outside
  subgraph python_app___Aroot ["Python scripts . · binary"]
    python_app___Aroot__model_T2epy["Python file model.py"]
    python_app___Aroot__train_T2epy["Python file train.py"]
    python_app___Aroot__data["folder data"]
    python_app___Aroot__explore_T2eipynb["notebook explore.ipynb"]
  end
  python_app___Aroot__train_T2epy --> python_app___Aroot__model_T2epy
  python_app___Aroot__train_T2epy --> outside_service__service_weights_and_biases
  python_app___Aroot__data --> python_app___Aroot__model_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `train.py`](@root/train~2epy.md) · Trains the model on the words. · uses 2, used by 0
- [folder `data`](@root/data.md) · No description yet. · uses 1, used by 0
- [notebook `explore.ipynb`](@root/explore~2eipynb.md) · No description yet. · uses 0, used by 0

### Row 2

- [Python file `model.py`](@root/model~2epy.md) · The net. · uses 0, used by 2
