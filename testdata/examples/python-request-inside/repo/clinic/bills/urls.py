from django.urls import include, path
from rest_framework.routers import DefaultRouter

from clinic.bills.views import BillViewSet, PayBill

router = DefaultRouter()
router.register("all", BillViewSet)

urlpatterns = [
    path("", include(router.urls)),
    path("<int:pk>/pay/", PayBill.as_view()),
]
