"""What happens by itself when a row changes."""
from django.db.models.signals import post_delete
from django.dispatch import receiver

from .models import Change


@receiver(post_delete)
def write_down(sender, instance, **kwargs):
    """It hears the removal of a row of each model."""
    Change.objects.create(text=sender.__name__)
