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

5 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Python scripts `.`](python-app/@root.md) · [`data/words/clean.py`](../../data/words/clean.py)
- [Python file `data/words/clean.py`](python-app/@root/data/words/clean~2epy.md) · [`data/words/clean.py`](../../data/words/clean.py)
- [folder `data`](python-app/@root/data.md) · [`data/words/clean.py`](../../data/words/clean.py)
- [folder `data/words`](python-app/@root/data/words.md) · [`data/words/clean.py`](../../data/words/clean.py)
- [notebook `explore.ipynb`](python-app/@root/explore~2eipynb.md) · [`explore.ipynb`](../../explore.ipynb)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot("Python scripts . · binary")
  outside_service__service_weights_and_biases[/"experiment tracking Weights #38; Biases"/]
  python_app___Aroot --> outside_service__service_weights_and_biases
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Python scripts `.`](python-app/@root.md) · binary · No description yet. · uses 1, used by 0

### Row 2

- [experiment tracking `Weights & Biases`](outside-service/service-weights-and-biases.md) · Experiment tracking. · uses 0, used by 1
