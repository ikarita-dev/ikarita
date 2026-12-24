---
type: Part
title: "Python file dags/weekly_report.py"
description: "Writes the report of the week."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Airflow project `.`](../../@root.md) › [folder `dags`](../dags.md) › Python file `dags/weekly_report.py`

# Python file `dags/weekly_report.py`

- Kind: Python file
- Code: [`dags/weekly_report.py`](../../../../../dags/weekly_report.py)

## What it does

> Writes the report of the week.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Airflow DAG `weekly_report`](../../../job/airflow-dag-weekly_report.md) · exact · runs `weekly_report` · [`dags/weekly_report.py:5`](../../../../../dags/weekly_report.py#L5)

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]:::outside
  python_app___Aroot__dags__weekly_Ureport_T2epy["Python file weekly_report.py"]:::this
  job__airflow_dag_weekly_Ureport --> python_app___Aroot__dags__weekly_Ureport_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
