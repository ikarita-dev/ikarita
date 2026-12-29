---
type: Part
title: "Python file library/main.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › Python file `library/main.py`

# Python file `library/main.py`

- Kind: Python file
- Code: [`library/main.py`](../../../../../library/main.py)

## What it does

No description yet.

## Entry points and pages

- CLI `library` · [`library/main.py:11`](../../../../../library/main.py#L11)

## Uses

- [FastAPI router `library/notices.py`](notices~2epy.md) · exact · import · [`library/main.py:4`](../../../../../library/main.py#L4)
- [FastAPI router `library/routes.py`](routes~2epy.md) · exact · import · [`library/main.py:4`](../../../../../library/main.py#L4)

Indirect: 7 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `/any/{kind}`, `/kind`, `/loans`, `/loans/{key}`, `/members`, `/members/old`, `/members/{key}`, `/notices/{member}`, `/notices/{member}/clean`, `/tags/{key}`, `/tools`, `/tools/names`, `/tools/{key}`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library__main_T2epy["Python file main.py"]:::this
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__notices_T2epy
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__routes_T2epy
  classDef this stroke-width:3px
```
