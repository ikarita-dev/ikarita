from rest_framework import serializers

from orders.models import Order


class OrderSerializer(serializers.ModelSerializer):
    """The JSON form of an order."""

    class Meta:
        model = Order
        fields = ["id"]
