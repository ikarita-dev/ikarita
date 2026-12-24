"""Shows one boat."""
from rest_framework.decorators import api_view


@api_view(["GET", "PATCH"])
def boat(request, name):
    return None
