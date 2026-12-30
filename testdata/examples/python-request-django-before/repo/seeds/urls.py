"""The addresses of the API."""
from django.urls import include, path
from rest_framework.routers import DefaultRouter

from . import api

router = DefaultRouter()
router.register("packets", api.PacketViewSet)

urlpatterns = [
    path("", include(router.urls)),
    path("notes/", api.notes),
    path("stock/", api.StockView.as_view()),
]
