"""Finds the member of a program by its badge."""
from rest_framework.authentication import BaseAuthentication

from .models import Badge


class BadgeAuthentication(BaseAuthentication):
    def authenticate(self, request):
        text = request.headers.get("X-Badge")
        badge = Badge.objects.select_related("member").filter(text=text).first()
        return (badge.member, badge) if badge else None
