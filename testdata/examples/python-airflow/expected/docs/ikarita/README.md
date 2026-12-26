---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

3 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Airflow project `.`](python-app/@root.md) · [`requirements.txt`](../../requirements.txt)
- [folder `dags`](python-app/@root/dags.md) · [`dags/by_hand.py`](../../dags/by_hand.py)
- [folder `dags/sales`](python-app/@root/dags/sales.md) · [`dags/sales/__init__.py`](../../dags/sales/__init__.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]
  python_app___Aroot("Airflow project . · binary")
  job__airflow_dag_daily_Usales --> python_app___Aroot
  job__airflow_dag_weekly_Ureport --> python_app___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Airflow DAG `daily_sales`](job/airflow-dag-daily_sales.md) · Airflow DAG. · uses 1, used by 0
- [Airflow DAG `weekly_report`](job/airflow-dag-weekly_report.md) · Airflow DAG. · uses 1, used by 0

### Row 2

- [Airflow project `.`](python-app/@root.md) · binary · No description yet. · uses 0, used by 2
