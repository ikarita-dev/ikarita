---
type: Part
title: "Python file parcel/labels.py"
description: "Makes the labels of the parcels."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `parcel`](../../@root.md) › [folder `parcel`](../parcel.md) › Python file `parcel/labels.py`

# Python file `parcel/labels.py`

- Kind: Python file
- Code: [`parcel/labels.py`](../../../../../parcel/labels.py)

## What it does

> Makes the labels of the parcels.

## Entry points and pages

- CLI `parcel labels new` · [`parcel/labels.py:13`](../../../../../parcel/labels.py#L13)
- CLI `parcel labels …` · [`parcel/labels.py:18`](../../../../../parcel/labels.py#L18)

## Uses

- [Python file `parcel/config.py`](config~2epy.md) · exact · import · [`parcel/labels.py:4`](../../../../../parcel/labels.py#L4)

## Used by

- [Python file `parcel/cli.py`](cli~2epy.md) · exact · import · [`parcel/cli.py:4`](../../../../../parcel/cli.py#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__parcel__cli_T2epy["Python file cli.py"]
  python_app___Aroot__parcel__config_T2epy["Python file config.py"]
  python_app___Aroot__parcel__labels_T2epy["Python file labels.py"]:::this
  python_app___Aroot__parcel__cli_T2epy --> python_app___Aroot__parcel__labels_T2epy
  python_app___Aroot__parcel__labels_T2epy --> python_app___Aroot__parcel__config_T2epy
  classDef this stroke-width:3px
```
