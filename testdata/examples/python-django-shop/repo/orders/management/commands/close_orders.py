from django.core.management.base import BaseCommand

from orders.models import Order


class Command(BaseCommand):
    """Closes the orders that nobody paid."""

    def handle(self, *args, **options):
        Order.objects.filter(paid=False).delete()
