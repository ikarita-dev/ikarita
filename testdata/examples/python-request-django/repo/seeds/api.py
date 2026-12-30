"""The API of the packets, their notes and the stock."""
from rest_framework import viewsets
from rest_framework.decorators import action, api_view
from rest_framework.response import Response
from rest_framework.views import APIView

from .models import Note, Packet, Stock
from .serializers import NoteSerializer, PacketPageSerializer, PacketSerializer


class PacketViewSet(viewsets.ModelViewSet):
    queryset = Packet.objects.all()

    def get_serializer_class(self):
        if self.action == "retrieve":
            return PacketPageSerializer
        return PacketSerializer

    def perform_create(self, serializer):
        serializer.save(owner=self.request.user)

    @action(detail=True, methods=["post"])
    def empty(self, request, pk=None):
        packet = self.get_object()
        packet.grams = 0
        packet.save(update_fields=["grams"])
        return Response(status=204)


@api_view(["GET", "POST"])
def notes(request):
    if request.method == "GET":
        found = Note.objects.filter(packet__owner=request.user)
        return Response(NoteSerializer(found, many=True).data)
    form = NoteSerializer(data=request.data)
    form.is_valid(raise_exception=True)
    form.save()
    return Response(form.data, status=201)


class StockView(APIView):
    authentication_classes = []

    def get(self, request):
        found = Stock.objects.select_related("packet")
        return Response([own.packet.grams for own in found])
