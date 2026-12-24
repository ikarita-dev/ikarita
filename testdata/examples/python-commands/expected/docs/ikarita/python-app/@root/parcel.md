---
type: Part
title: "folder parcel"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Flask app `parcel`](../@root.md) › folder `parcel`

# folder `parcel`

- Kind: folder
- Code: [`parcel/__init__.py`](../../../../parcel/__init__.py)

## What it does

No description yet.

## Entry points and pages

- CLI `flask seed` · [Python file `parcel/web.py`](parcel/web~2epy.md) · [`parcel/web.py:9`](../../../../parcel/web.py#L9)
- CLI `flask stock count` · [Python file `parcel/web.py`](parcel/web~2epy.md) · [`parcel/web.py:14`](../../../../parcel/web.py#L14)
- CLI `parcel` · [Python file `parcel/cli.py`](parcel/cli~2epy.md) · [`parcel/cli.py:8`](../../../../parcel/cli.py#L8)
- CLI `parcel labels new` · [Python file `parcel/labels.py`](parcel/labels~2epy.md) · [`parcel/labels.py:13`](../../../../parcel/labels.py#L13)
- CLI `parcel labels …` · [Python file `parcel/labels.py`](parcel/labels~2epy.md) · [`parcel/labels.py:18`](../../../../parcel/labels.py#L18)
- CLI `parcel print-all` · [Python file `parcel/cli.py`](parcel/cli~2epy.md) · [`parcel/cli.py:24`](../../../../parcel/cli.py#L24)
- CLI `parcel send` · [Python file `parcel/cli.py`](parcel/cli~2epy.md) · [`parcel/cli.py:14`](../../../../parcel/cli.py#L14)
- CLI `parcel where` · [Python file `parcel/cli.py`](parcel/cli~2epy.md) · [`parcel/cli.py:19`](../../../../parcel/cli.py#L19)
- CLI `parcel-admin` · [Python file `parcel/admin.py`](parcel/admin~2epy.md) · [`parcel/admin.py:15`](../../../../parcel/admin.py#L15)
- CLI `parcel-admin close-depot` · [Python file `parcel/admin.py`](parcel/admin~2epy.md) · [`parcel/admin.py:11`](../../../../parcel/admin.py#L11)
- CLI `parcel-admin users add` · [Python file `parcel/users.py`](parcel/users~2epy.md) · [`parcel/users.py:8`](../../../../parcel/users.py#L8)
- CLI `python -m parcel.report` · [Python file `parcel/report/__main__.py`](parcel/report/__main__~2epy.md) · [`parcel/report/__main__.py`](../../../../parcel/report/__main__.py)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 8 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__parcel ["folder parcel"]
    python_app___Aroot__parcel___U_Umain_U_U_T2epy["Python file __main__.py"]
    python_app___Aroot__parcel__admin_T2epy["Python file admin.py"]
    python_app___Aroot__parcel__cli_T2epy["Python file cli.py"]
    python_app___Aroot__parcel__config_T2epy["Python file config.py"]
    python_app___Aroot__parcel__labels_T2epy["Python file labels.py"]
    python_app___Aroot__parcel__users_T2epy["Python file users.py"]
    python_app___Aroot__parcel__web_T2epy["Python file web.py"]
    python_app___Aroot__parcel__report["folder report"]
  end
  python_app___Aroot__parcel___U_Umain_U_U_T2epy --> python_app___Aroot__parcel__cli_T2epy
  python_app___Aroot__parcel__admin_T2epy --> python_app___Aroot__parcel__users_T2epy
  python_app___Aroot__parcel__cli_T2epy --> python_app___Aroot__parcel__labels_T2epy
  python_app___Aroot__parcel__labels_T2epy --> python_app___Aroot__parcel__config_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `parcel/__main__.py`](parcel/__main__~2epy.md) · Runs the same program as the command parcel. · uses 1, used by 0
- [Python file `parcel/admin.py`](parcel/admin~2epy.md) · The commands of the depot, with Typer. · uses 1, used by 0
- [Python file `parcel/web.py`](parcel/web~2epy.md) · A small site with its own commands. · uses 0, used by 0
- [folder `parcel/report`](parcel/report.md) · No description yet. · uses 0, used by 0

### Row 2

- [Python file `parcel/cli.py`](parcel/cli~2epy.md) · The commands that a sender types. · uses 1, used by 1

### Row 3

- [Python file `parcel/config.py`](parcel/config~2epy.md) · Reads the settings. · uses 0, used by 1
- [Python file `parcel/labels.py`](parcel/labels~2epy.md) · Makes the labels of the parcels. · uses 1, used by 1
- [Python file `parcel/users.py`](parcel/users~2epy.md) · Adds and removes the people of the depot. · uses 0, used by 1
