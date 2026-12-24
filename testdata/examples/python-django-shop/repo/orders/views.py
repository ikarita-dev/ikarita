from django.shortcuts import render

from .models import Order
from .services.refunds import refund


def order_list(request):
    return render(request, "orders/list.html", {"orders": Order.objects.all()})


def refund_order(request, pk):
    refund(Order.objects.get(pk=pk))
    return order_list(request)
