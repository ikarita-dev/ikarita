---
type: Part
title: "Airflow project ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Airflow project `.`

# Airflow project `.`

- Kind: Airflow project
- Output: binary
- Code: [`requirements.txt`](../../../requirements.txt)
- Tags: `apache-airflow`, `pandas`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Airflow DAG `daily_sales`](../job/airflow-dag-daily_sales.md) · exact · 1 relation of a part inside · [`dags/daily_sales.py:9`](../../../dags/daily_sales.py#L9)
- [Airflow DAG `weekly_report`](../job/airflow-dag-weekly_report.md) · exact · 1 relation of a part inside · [`dags/weekly_report.py:5`](../../../dags/weekly_report.py#L5)

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]
  python_app___Aroot("Airflow project . · binary"):::this
  job__airflow_dag_daily_Usales --> python_app___Aroot
  job__airflow_dag_weekly_Ureport --> python_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]:::outside
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]:::outside
  subgraph python_app___Aroot ["Airflow project . · binary"]
    python_app___Aroot__dags["folder dags"]
  end
  job__airflow_dag_daily_Usales --> python_app___Aroot__dags
  job__airflow_dag_weekly_Ureport --> python_app___Aroot__dags
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `dags`](@root/dags.md) · No description yet. · uses 0, used by 2
