"""The work that nobody waits for."""
from celery import shared_task


@shared_task
def close_day():
    pass


@shared_task(name="orders")
def look_for_orders():
    pass


@shared_task
def bake():
    pass


@shared_task
def count_flour():
    pass


@shared_task
def send_mail(address):
    """No schedule: the code of the app sends it."""
