from django.urls import path

from . import views

urlpatterns = [
    path("", views.order_list),
    path("<int:pk>/refund/", views.refund_order),
]
