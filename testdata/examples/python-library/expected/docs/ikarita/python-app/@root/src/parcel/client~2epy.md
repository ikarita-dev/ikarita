---
type: Part
title: "Python file src/parcel/client.py"
description: "Asks the post for the state of a parcel."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [command-line program `parcel-post`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/parcel`](../parcel.md) › Python file `src/parcel/client.py`

# Python file `src/parcel/client.py`

- Kind: Python file
- Code: [`src/parcel/client.py`](../../../../../../src/parcel/client.py)

## What it does

> Asks the post for the state of a parcel.

## Entry points and pages

None.

## Uses

- [Python file `src/parcel/_models.py`](_models~2epy.md) · exact · import · [`src/parcel/client.py:17`](../../../../../../src/parcel/client.py#L17)
- [Python file `src/parcel/errors.py`](errors~2epy.md) · exact · import · [`src/parcel/client.py:14`](../../../../../../src/parcel/client.py#L14)

## Used by

- [Python file `src/parcel/cli.py`](cli~2epy.md) · exact · import · [`src/parcel/cli.py:5`](../../../../../../src/parcel/cli.py#L5)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__src__parcel___Umodels_T2epy["Python file _models.py"]
  python_app___Aroot__src__parcel__cli_T2epy["Python file cli.py"]
  python_app___Aroot__src__parcel__client_T2epy["Python file client.py"]:::this
  python_app___Aroot__src__parcel__errors_T2epy["Python file errors.py"]
  python_app___Aroot__src__parcel__cli_T2epy --> python_app___Aroot__src__parcel__client_T2epy
  python_app___Aroot__src__parcel__client_T2epy --> python_app___Aroot__src__parcel___Umodels_T2epy
  python_app___Aroot__src__parcel__client_T2epy --> python_app___Aroot__src__parcel__errors_T2epy
  classDef this stroke-width:3px
```
