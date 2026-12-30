"""The plots of the garden. `Dated` has no table, and `SunnyPlot` has the one
of `Plot`."""
from django.conf import settings
from django.db import models


class Dated(models.Model):
    made = models.DateTimeField(auto_now_add=True)
    is_open = models.BooleanField(default=True)

    class Meta:
        abstract = True

    def close(self):
        self.is_open = False
        self.save()


class PlotRows(models.QuerySet):
    def is_free(self):
        return self.filter(keeper=None)


class Plot(Dated):
    name = models.CharField(max_length=40)
    keeper = models.ForeignKey(
        settings.AUTH_USER_MODEL, null=True, on_delete=models.SET_NULL, related_name="plots"
    )
    helpers = models.ManyToManyField(settings.AUTH_USER_MODEL, related_name="helps")

    objects = PlotRows.as_manager()

    class Meta:
        db_table = "plot"


class SunnyPlot(Plot):
    class Meta:
        proxy = True


class Note(models.Model):
    plot = models.ForeignKey(Plot, on_delete=models.CASCADE, related_name="notes")
    text = models.TextField()


class Visit(models.Model):
    plot = models.ForeignKey(Plot, null=True, on_delete=models.SET_NULL)
