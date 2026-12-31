import stripe

from clinic.bills.models import Bill


def pay(bill: Bill) -> str:
    charge = stripe.PaymentIntent.create(amount=bill.amount, currency="eur")
    return charge.id
