---
type: Part
title: "Flask app parcel"
description: "Sends parcels and follows them from a terminal."
x-ikarita-format: "1"
---

[Map](../README.md) › Flask app `parcel`

# Flask app `parcel`

- Kind: Flask app
- Output: binary, website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `click`, `django`, `flask`, `typer`

## What it does

The `description` in `pyproject.toml`: Sends parcels and follows them from a terminal.

## Entry points and pages

- CLI `flask seed` · [Python file `parcel/web.py`](@root/parcel/web~2epy.md) · [`parcel/web.py:9`](../../../parcel/web.py#L9)
- CLI `flask stock count` · [Python file `parcel/web.py`](@root/parcel/web~2epy.md) · [`parcel/web.py:14`](../../../parcel/web.py#L14)
- CLI `manage.py close_day` · [Python file `depot/management/commands/close_day.py`](@root/depot/management/commands/close_day~2epy.md) · [`depot/management/commands/close_day.py:7`](../../../depot/management/commands/close_day.py#L7)
- CLI `parcel` · [Python file `parcel/cli.py`](@root/parcel/cli~2epy.md) · [`parcel/cli.py:8`](../../../parcel/cli.py#L8)
- CLI `parcel labels new` · [Python file `parcel/labels.py`](@root/parcel/labels~2epy.md) · [`parcel/labels.py:13`](../../../parcel/labels.py#L13)
- CLI `parcel labels …` · [Python file `parcel/labels.py`](@root/parcel/labels~2epy.md) · [`parcel/labels.py:18`](../../../parcel/labels.py#L18)
- CLI `parcel print-all` · [Python file `parcel/cli.py`](@root/parcel/cli~2epy.md) · [`parcel/cli.py:24`](../../../parcel/cli.py#L24)
- CLI `parcel send` · [Python file `parcel/cli.py`](@root/parcel/cli~2epy.md) · [`parcel/cli.py:14`](../../../parcel/cli.py#L14)
- CLI `parcel where` · [Python file `parcel/cli.py`](@root/parcel/cli~2epy.md) · [`parcel/cli.py:19`](../../../parcel/cli.py#L19)
- CLI `parcel-admin` · [Python file `parcel/admin.py`](@root/parcel/admin~2epy.md) · [`parcel/admin.py:15`](../../../parcel/admin.py#L15)
- CLI `parcel-admin close-depot` · [Python file `parcel/admin.py`](@root/parcel/admin~2epy.md) · [`parcel/admin.py:11`](../../../parcel/admin.py#L11)
- CLI `parcel-admin users add` · [Python file `parcel/users.py`](@root/parcel/users~2epy.md) · [`parcel/users.py:8`](../../../parcel/users.py#L8)
- CLI `python -m parcel.report` · [Python file `parcel/report/__main__.py`](@root/parcel/report/__main__~2epy.md) · [`parcel/report/__main__.py`](../../../parcel/report/__main__.py)
- CLI `python weigh.py` · [Python file `weigh.py`](@root/weigh~2epy.md) · [`weigh.py:8`](../../../weigh.py#L8)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot ["Flask app parcel · binary, website"]
    python_app___Aroot__weigh_T2epy["Python file weigh.py"]
    python_app___Aroot__depot["folder depot"]
    python_app___Aroot__parcel["folder parcel"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `weigh.py`](@root/weigh~2epy.md) · Weighs one parcel. · uses 0, used by 0
- [folder `depot`](@root/depot.md) · No description yet. · uses 0, used by 0
- [folder `parcel`](@root/parcel.md) · No description yet. · uses 0, used by 0
