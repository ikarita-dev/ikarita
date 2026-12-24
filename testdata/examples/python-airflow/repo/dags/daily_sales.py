"""Adds up the sales of the day."""
from datetime import datetime

from airflow import DAG
from airflow.operators.python import PythonOperator

from sales import add_up

with DAG("daily_sales", schedule="@daily", start_date=datetime(2026, 1, 1)) as dag:
    PythonOperator(task_id="add_up", python_callable=add_up.run)
