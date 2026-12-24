---
type: Part
title: "Django project django-choice"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Django project `django-choice`

# Django project `django-choice`

- Kind: Django project
- Output: website
- Code: [`django-choice/requirements.txt`](../../../django-choice/requirements.txt)
- Tags: `django`

## What it does

No description yet.

Not on the map: 1 configuration file.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`django-choice/site/models.py:1`](../../../django-choice/site/models.py#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app__django_T2dchoice("Django project django-choice · website"):::this
  python_app__django_T2dchoice --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__django_T2dchoice ["Django project django-choice · website"]
    python_app__django_T2dchoice__site["Django app site"]
  end
  python_app__django_T2dchoice__site --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django app `django-choice/site`](django~2dchoice/site.md) · No description yet. · uses 1, used by 0
