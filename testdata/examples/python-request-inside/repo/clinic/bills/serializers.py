from rest_framework import serializers

from clinic.bills.models import Bill


class BillSerializer(serializers.ModelSerializer):
    class Meta:
        model = Bill
        fields = ["id", "visit", "amount", "is_paid"]
