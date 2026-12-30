"""What happens by itself when a row changes."""
from django.db.models.signals import post_delete, post_save
from django.dispatch import receiver

from .models import Change, Packet, Stock


@receiver(post_save, sender=Packet)
def start_stock(sender, instance, created, **kwargs):
    if created:
        Stock.objects.create(packet=instance, grams=instance.grams)


@receiver(post_delete)
def write_down(sender, instance, **kwargs):
    """It hears the removal of a row of each model."""
    Change.objects.create(text=sender.__name__)
