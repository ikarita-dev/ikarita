"""The API of the boats and the trips."""
from rest_framework import mixins, viewsets
from rest_framework.decorators import action
from rest_framework.routers import DefaultRouter

from .models import Boat, Trip


class BoatViewSet(viewsets.ModelViewSet):
    queryset = Boat.objects.all()
    lookup_field = "slug"

    @action(detail=True, methods=["post"], url_path="to-dock")
    def dock(self, request, slug=None):
        return None

    @action(detail=False)
    def free(self, request):
        return None


class TripViewSet(mixins.ListModelMixin, mixins.CreateModelMixin, viewsets.GenericViewSet):
    queryset = Trip.objects.all()

    def create(self, request):
        return None


class HarbourViewSet(viewsets.ReadOnlyModelViewSet):
    queryset = Boat.objects.all()


router = DefaultRouter()
router.register(r"boats", BoatViewSet)
router.register(r"trips", TripViewSet)
router.register(r"harbours", HarbourViewSet, basename="harbour")
