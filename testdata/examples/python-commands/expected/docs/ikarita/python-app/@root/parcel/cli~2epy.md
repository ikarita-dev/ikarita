---
type: Part
title: "Python file parcel/cli.py"
description: "The commands that a sender types."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `parcel`](../../@root.md) › [folder `parcel`](../parcel.md) › Python file `parcel/cli.py`

# Python file `parcel/cli.py`

- Kind: Python file
- Code: [`parcel/cli.py`](../../../../../parcel/cli.py)

## What it does

> The commands that a sender types.

## Entry points and pages

- CLI `parcel` · [`parcel/cli.py:8`](../../../../../parcel/cli.py#L8)
- CLI `parcel print-all` · [`parcel/cli.py:24`](../../../../../parcel/cli.py#L24)
- CLI `parcel send` · [`parcel/cli.py:14`](../../../../../parcel/cli.py#L14)
- CLI `parcel where` · [`parcel/cli.py:19`](../../../../../parcel/cli.py#L19)

## Uses

- [Python file `parcel/labels.py`](labels~2epy.md) · exact · import · [`parcel/cli.py:4`](../../../../../parcel/cli.py#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [Python file `parcel/__main__.py`](__main__~2epy.md) · exact · import · [`parcel/__main__.py:2`](../../../../../parcel/__main__.py#L2)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__parcel___U_Umain_U_U_T2epy["Python file __main__.py"]
  python_app___Aroot__parcel__cli_T2epy["Python file cli.py"]:::this
  python_app___Aroot__parcel__labels_T2epy["Python file labels.py"]
  python_app___Aroot__parcel___U_Umain_U_U_T2epy --> python_app___Aroot__parcel__cli_T2epy
  python_app___Aroot__parcel__cli_T2epy --> python_app___Aroot__parcel__labels_T2epy
  classDef this stroke-width:3px
```
