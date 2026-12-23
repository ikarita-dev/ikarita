---
type: Part
title: "experiment tracking Weights & Biases"
description: "Experiment tracking."
x-ikarita-format: "1"
---

[Map](../README.md) › experiment tracking `Weights & Biases`

# experiment tracking `Weights & Biases`

- Kind: experiment tracking
- Role: outside service
- Code: [`train.py:4`](../../../train.py#L4)

## Used for

`. ›`

- [Python file `train.py`](../python-app/@root/train~2epy.md): Trains the model on the words. Package `wandb`.

## What it does

- Package: `wandb in train.py`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Python scripts `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`train.py:4`](../../../train.py#L4)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("Python scripts . · binary")
  outside_service__service_weights_and_biases[/"experiment tracking Weights #38; Biases"/]:::this
  python_app___Aroot --> outside_service__service_weights_and_biases
  classDef this stroke-width:3px
```
