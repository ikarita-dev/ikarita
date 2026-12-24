---
type: Part
title: "folder src/parcel"
description: "Sends parcels."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `parcel-post`](../../@root.md) › [folder `src`](../src.md) › folder `src/parcel`

# folder `src/parcel`

- Kind: folder
- Code: [`src/parcel/__init__.py`](../../../../../src/parcel/__init__.py)

## What it does

> Sends parcels.

## Entry points and pages

- CLI `parcel` · [Python file `src/parcel/cli.py`](parcel/cli~2epy.md) · [`src/parcel/cli.py:9`](../../../../../src/parcel/cli.py#L9)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 5 parts inside, 0 related parts outside and 6 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__src__parcel ["folder parcel"]
    python_app___Aroot__src__parcel___Umodels_T2epy["Python file _models.py"]
    python_app___Aroot__src__parcel__cli_T2epy["Python file cli.py"]
    python_app___Aroot__src__parcel__client_T2epy["Python file client.py"]
    python_app___Aroot__src__parcel__errors_T2epy["Python file errors.py"]
    python_app___Aroot__src__parcel__plugins_T2epy["Python file plugins.py"]
  end
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel___Umodels_T2epy
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel__client_T2epy
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel__errors_T2epy
  python_app___Aroot__src__parcel__client_T2epy --> python_app___Aroot__src__parcel___Umodels_T2epy
  python_app___Aroot__src__parcel__client_T2epy --> python_app___Aroot__src__parcel__errors_T2epy
  python_app___Aroot__src__parcel__plugins_T2epy --> python_app___Aroot__src__parcel__errors_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `src/parcel/cli.py`](parcel/cli~2epy.md) · The command `parcel`. · uses 3, used by 0
- [Python file `src/parcel/plugins.py`](parcel/plugins~2epy.md) · No description yet. · uses 1, used by 0

### Row 2

- [Python file `src/parcel/_models.py`](parcel/_models~2epy.md) · One box with an address. · uses 0, used by 2
- [Python file `src/parcel/client.py`](parcel/client~2epy.md) · Asks the post for the state of a parcel. · uses 2, used by 1
- [Python file `src/parcel/errors.py`](parcel/errors~2epy.md) · The post does not find the parcel. · uses 0, used by 3
