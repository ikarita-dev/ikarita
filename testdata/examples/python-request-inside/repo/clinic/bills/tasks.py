from celery import shared_task

from clinic.bills.models import Bill
from clinic.bills.payments import pay


@shared_task
def send_open_bills():
    return Bill.objects.filter(is_paid=False).count()


@shared_task
def check_payments():
    for bill in Bill.objects.filter(is_paid=False):
        pay(bill)


@shared_task
def drop_draft_bills():
    Bill.objects.filter(amount=0).delete()
