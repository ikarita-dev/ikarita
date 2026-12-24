"""The addresses of the tickets."""
from django.contrib.auth.decorators import login_required
from django.urls import path
from django.views.decorators.cache import cache_page

from . import views

changes = [
    path("<int:pk>/cancel/", views.cancel),
    path("<int:pk>/", login_required(views.TicketEdit.as_view())),
]

urlpatterns = [
    path("", cache_page(60)(views.TicketList.as_view())),
    path("buy/", views.Buy.as_view()),
    *changes,
]
