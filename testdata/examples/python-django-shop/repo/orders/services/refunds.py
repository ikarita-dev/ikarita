"""Gives the money of an order back to the customer."""

import stripe

from orders.tasks import send_receipt


def refund(order):
    stripe.Refund.create(charge=order.charge)
    send_receipt.delay(order.pk)
