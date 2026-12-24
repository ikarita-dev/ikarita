---
type: Part
title: "Python file train.py"
description: "Trains the model on the words."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python scripts `.`](../@root.md) › Python file `train.py`

# Python file `train.py`

- Kind: Python file
- Code: [`train.py`](../../../../train.py)

## What it does

> Trains the model on the words.

## Entry points and pages

None.

## Uses

- [Python file `model.py`](model~2epy.md) · exact · import · [`train.py:5`](../../../../train.py#L5)
- [experiment tracking `Weights & Biases`](../../outside-service/service-weights-and-biases.md) · exact · package `wandb` · [`train.py:4`](../../../../train.py#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__model_T2epy["Python file model.py"]
  python_app___Aroot__train_T2epy["Python file train.py"]:::this
  outside_service__service_weights_and_biases[/"experiment tracking Weights #38; Biases"/]:::outside
  python_app___Aroot__train_T2epy --> python_app___Aroot__model_T2epy
  python_app___Aroot__train_T2epy --> outside_service__service_weights_and_biases
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
