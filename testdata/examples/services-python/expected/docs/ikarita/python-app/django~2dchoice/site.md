---
type: Part
title: "Django app django-choice/site"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `django-choice`](../django~2dchoice.md) › Django app `django-choice/site`

# Django app `django-choice/site`

- Kind: Django app
- Code: [`django-choice/site/models.py`](../../../../django-choice/site/models.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`django-choice/site/models.py:1`](../../../../django-choice/site/models.py#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__django_T2dchoice__site["Django app site"]:::this
  python_app__django_T2dchoice__site --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__django_T2dchoice__site ["Django app site"]
    python_app__django_T2dchoice__site__models_T2epy["Django models models.py"]
    python_app__django_T2dchoice__site__settings_T2epy["Django settings settings.py"]
  end
  python_app__django_T2dchoice__site__models_T2epy --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django models `django-choice/site/models.py`](site/models~2epy.md) · No description yet. · uses 1, used by 0
- [Django settings `django-choice/site/settings.py`](site/settings~2epy.md) · No description yet. · uses 0, used by 0
