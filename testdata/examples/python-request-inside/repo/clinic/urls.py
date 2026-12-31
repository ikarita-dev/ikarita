from django.urls import include, path

urlpatterns = [
    path("visits/", include("clinic.visits.urls")),
    path("bills/", include("clinic.bills.urls")),
]
