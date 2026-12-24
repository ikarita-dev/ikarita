---
type: Part
title: "Python file src/parcel/cli.py"
description: "The command `parcel`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [command-line program `parcel-post`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/parcel`](../parcel.md) › Python file `src/parcel/cli.py`

# Python file `src/parcel/cli.py`

- Kind: Python file
- Code: [`src/parcel/cli.py`](../../../../../../src/parcel/cli.py)

## What it does

> The command `parcel`.

## Entry points and pages

- CLI `parcel` · [`src/parcel/cli.py:9`](../../../../../../src/parcel/cli.py#L9)

## Uses

- [Python file `src/parcel/_models.py`](_models~2epy.md) · exact · import · [`src/parcel/cli.py:5`](../../../../../../src/parcel/cli.py#L5)
- [Python file `src/parcel/client.py`](client~2epy.md) · exact · import · [`src/parcel/cli.py:5`](../../../../../../src/parcel/cli.py#L5)
- [Python file `src/parcel/errors.py`](errors~2epy.md) · exact · import · [`src/parcel/cli.py:5`](../../../../../../src/parcel/cli.py#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__src__parcel___Umodels_T2epy["Python file _models.py"]
  python_app___Aroot__src__parcel__cli_T2epy["Python file cli.py"]:::this
  python_app___Aroot__src__parcel__client_T2epy["Python file client.py"]
  python_app___Aroot__src__parcel__errors_T2epy["Python file errors.py"]
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel___Umodels_T2epy
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel__client_T2epy
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel__errors_T2epy
  classDef this stroke-width:3px
```
