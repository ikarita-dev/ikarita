---
type: Part
title: "FastAPI app library"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `library`

# FastAPI app `library`

- Kind: FastAPI app
- Output: binary, website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `fastapi`, `pydantic`, `sqlalchemy`

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /members/{key}` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:54`](../../../library/routes.py#L54)
- REST `DELETE /notices/{member}` · [FastAPI router `library/notices.py`](@root/library/notices~2epy.md) · [`library/notices.py:11`](../../../library/notices.py#L11)
- REST `DELETE /tags/{key}` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:66`](../../../library/routes.py#L66)
- REST `GET /any/{kind}` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:72`](../../../library/routes.py#L72)
- REST `GET /kind` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:77`](../../../library/routes.py#L77)
- REST `GET /members` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:48`](../../../library/routes.py#L48)
- REST `GET /members/old` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:61`](../../../library/routes.py#L61)
- REST `GET /tools` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:18`](../../../library/routes.py#L18)
- REST `GET /tools/names` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:23`](../../../library/routes.py#L23)
- REST `GET /tools/{key}` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:28`](../../../library/routes.py#L28)
- REST `PATCH /loans/{key}` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:41`](../../../library/routes.py#L41)
- REST `POST /loans` · [FastAPI router `library/routes.py`](@root/library/routes~2epy.md) · [`library/routes.py:34`](../../../library/routes.py#L34)
- REST `POST /notices/{member}/clean` · [FastAPI router `library/notices.py`](@root/library/notices~2epy.md) · [`library/notices.py:18`](../../../library/notices.py#L18)
- CLI `library` · [Python file `library/main.py`](@root/library/main~2epy.md) · [`library/main.py:11`](../../../library/main.py#L11)

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `aiosqlite`, package `sqlalchemy`, and 7 relations of parts inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app___Aroot("FastAPI app library · binary, website"):::this
  python_app___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app___Aroot ["FastAPI app library · binary, website"]
    python_app___Aroot__library["folder library"]
  end
  python_app___Aroot__library --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `library`](@root/library.md) · No description yet. · uses 1, used by 0
