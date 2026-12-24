"""The orders of a seller, with their lines."""

from django.conf import settings
from django.db import models


class Order(models.Model):
    """One purchase of a customer."""

    customer = models.ForeignKey("customers.Customer", on_delete=models.PROTECT)
    seller = models.ForeignKey(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    parent = models.ForeignKey("self", null=True, on_delete=models.SET_NULL)


class Line(models.Model):
    order = models.ForeignKey(Order, on_delete=models.CASCADE)
