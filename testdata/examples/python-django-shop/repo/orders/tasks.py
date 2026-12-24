from celery import shared_task


@shared_task
def send_receipt(order_id):
    # Imported here to break a cycle.
    from orders.models import Order

    return Order.objects.get(pk=order_id)
