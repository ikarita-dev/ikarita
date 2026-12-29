---
type: Part
title: "folder library"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `library`](../@root.md) › folder `library`

# folder `library`

- Kind: folder
- Code: [`library/__init__.py`](../../../../library/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /members/{key}` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:54`](../../../../library/routes.py#L54)
- REST `DELETE /notices/{member}` · [FastAPI router `library/notices.py`](library/notices~2epy.md) · [`library/notices.py:11`](../../../../library/notices.py#L11)
- REST `DELETE /tags/{key}` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:66`](../../../../library/routes.py#L66)
- REST `GET /any/{kind}` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:72`](../../../../library/routes.py#L72)
- REST `GET /kind` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:77`](../../../../library/routes.py#L77)
- REST `GET /members` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:48`](../../../../library/routes.py#L48)
- REST `GET /members/old` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:61`](../../../../library/routes.py#L61)
- REST `GET /tools` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:18`](../../../../library/routes.py#L18)
- REST `GET /tools/names` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:23`](../../../../library/routes.py#L23)
- REST `GET /tools/{key}` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:28`](../../../../library/routes.py#L28)
- REST `PATCH /loans/{key}` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:41`](../../../../library/routes.py#L41)
- REST `POST /loans` · [FastAPI router `library/routes.py`](library/routes~2epy.md) · [`library/routes.py:34`](../../../../library/routes.py#L34)
- REST `POST /notices/{member}/clean` · [FastAPI router `library/notices.py`](library/notices~2epy.md) · [`library/notices.py:18`](../../../../library/notices.py#L18)
- CLI `library` · [Python file `library/main.py`](library/main~2epy.md) · [`library/main.py:11`](../../../../library/main.py#L11)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 7 relations of parts inside · [`library/base.py:1`](../../../../library/base.py#L1)

## Used by

None.

## Addresses to check

- `base.py`: `/members/{key}`, `/tags/{key}`, `/tools/{key}`
- `db.py`: `/any/{kind}`, `/loans`, `/loans/{key}`, `/members`, `/members/old`, `/members/{key}`, `/notices/{member}`, `/notices/{member}/clean`, `/tags/{key}`, `/tools`, `/tools/names`, `/tools/{key}`
- `main.py`: `/any/{kind}`, `/kind`, `/loans`, `/loans/{key}`, `/members`, `/members/old`, `/members/{key}`, `/notices/{member}`, `/notices/{member}/clean`, `/tags/{key}`, `/tools`, `/tools/names`, `/tools/{key}`
- `models.py`: `/members/{key}`, `/tools`, `/tools/{key}`
- `notices.py`: `/notices/{member}`, `/notices/{member}/clean`
- `routes.py`: `/any/{kind}`, `/kind`, `/loans`, `/loans/{key}`, `/members`, `/members/old`, `/members/{key}`, `/tags/{key}`, `/tools`, `/tools/names`, `/tools/{key}`
- `store.py`: `/any/{kind}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library["folder library"]:::this
  python_app___Aroot__library --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 9 parts inside, 1 related part outside and 18 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app___Aroot__library ["folder library"]
    python_app___Aroot__library__answers_T2epy["Python file answers.py"]
    python_app___Aroot__library__base_T2epy["database models base.py"]
    python_app___Aroot__library__db_T2epy["Python file db.py"]
    python_app___Aroot__library__main_T2epy["Python file main.py"]
    python_app___Aroot__library__models_T2epy["database models models.py"]
    python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]
    python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
    python_app___Aroot__library__store_T2epy["Python file store.py"]
    python_app___Aroot__library__old["folder old"]
  end
  python_app___Aroot__library__base_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__db_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__notices_T2epy
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__routes_T2epy
  python_app___Aroot__library__models_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__models_T2epy --> python_app___Aroot__library__base_T2epy
  python_app___Aroot__library__notices_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__db_T2epy
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__models_T2epy
  python_app___Aroot__library__routes_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__answers_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__db_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__models_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__store_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__old
  python_app___Aroot__library__store_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__old --> data_store__database_sqlite
  python_app___Aroot__library__old --> python_app___Aroot__library__base_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `library/main.py`](library/main~2epy.md) · No description yet. · uses 2, used by 0

### Row 2

- [FastAPI router `library/notices.py`](library/notices~2epy.md) · No description yet. · uses 3, used by 1
- [FastAPI router `library/routes.py`](library/routes~2epy.md) · No description yet. · uses 6, used by 1

### Row 3

- [Python file `library/answers.py`](library/answers~2epy.md) · The form of an answer: no table. · uses 0, used by 1
- [database models `library/base.py`](library/base~2epy.md) · No description yet. · uses 1, used by 2
- [Python file `library/db.py`](library/db~2epy.md) · No description yet. · uses 1, used by 2
- [database models `library/models.py`](library/models~2epy.md) · No description yet. · uses 2, used by 2
- [Python file `library/store.py`](library/store~2epy.md) · A store of any class: the code says the class only when it runs. · uses 1, used by 1
- [folder `library/old`](library/old.md) · No description yet. · uses 2, used by 1
