---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`django-choice/site/models.py:1`](../../../django-choice/site/models.py#L1)

## Used for

`django-choice › site ›`

- [Django models `django-choice/site/models.py`](../python-app/django~2dchoice/site/models~2epy.md): No description yet. Package `django`.

`plain ›`

- [Python file `plain/log.py`](../python-app/plain/log~2epy.md): No description yet. Package `sqlite3`.

## What it does

- Package: `django in django-choice/requirements.txt`
- Package: `sqlite3 in plain/log.py`
- engine by default (the environment can change it): [`django-choice/site/settings.py:3`](../../../django-choice/site/settings.py#L3)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Django project `django-choice`](../python-app/django~2dchoice.md) · exact · 1 relation of a part inside · [`django-choice/site/models.py:1`](../../../django-choice/site/models.py#L1)
- [Python scripts `plain`](../python-app/plain.md) · exact · 1 relation of a part inside · [`plain/log.py:1`](../../../plain/log.py#L1)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  python_app__django_T2dchoice("Django project django-choice · website")
  python_app__plain("Python scripts plain · binary")
  python_app__django_T2dchoice --> data_store__database_sqlite
  python_app__plain --> data_store__database_sqlite
  classDef this stroke-width:3px
```
