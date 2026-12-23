from django.contrib import admin

from .models import Line, Order

admin.site.register([Order, Line])
