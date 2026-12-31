from rest_framework import viewsets
from rest_framework.response import Response
from rest_framework.views import APIView

from clinic.bills.models import Bill
from clinic.bills.payments import pay
from clinic.bills.serializers import BillSerializer


class BillViewSet(viewsets.ModelViewSet):
    queryset = Bill.objects.all()
    serializer_class = BillSerializer


class PayBill(APIView):
    def post(self, request, pk):
        bill = Bill.objects.get(pk=pk)
        number = pay(bill)
        bill.is_paid = True
        bill.save()
        return Response({"payment": number})
