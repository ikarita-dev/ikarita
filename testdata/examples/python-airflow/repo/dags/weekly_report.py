"""Writes the report of the week."""
from airflow.decorators import dag, task


@dag(schedule="0 6 * * 1", catchup=False)
def weekly_report():
    @task
    def write():
        pass

    write()


weekly_report()
