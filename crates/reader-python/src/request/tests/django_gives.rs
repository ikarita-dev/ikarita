//! The values that a view gives to its form (33m, D1168), and a condition or a
//! table between two others in a local name.

use super::django_views::whole;

const MODELS: &str = "\
from django.db import models
class Shop(models.Model):
    is_open = models.BooleanField()
class Timer(models.Model):
    name = models.CharField(max_length=9)
class Item(models.Model):
    name = models.CharField(max_length=9)
    shop = models.ForeignKey(Shop, models.CASCADE)
    friends = models.ManyToManyField('self')
";

const FORMS: &str = "\
from django import forms
from .models import Item, Timer
def start(kwargs):
    kwargs.setdefault('initial', {})
    timer_id = kwargs.get('timer', None)
    if timer_id:
        kwargs['initial'].update({'name': Timer.objects.get(id=timer_id).name})
    return kwargs
class Own(forms.ModelForm):
    class Meta:
        model = Item
        fields = ['name']
    def __init__(self, *args, **kwargs):
        self.timer_id = kwargs.get('timer', None)
        kwargs = start(kwargs)
        super().__init__(*args, **kwargs)
    def save(self, commit=True):
        row = super().save(commit=False)
        if commit:
            timer = None
            if self.timer_id is not None:
                timer = Timer.objects.filter(id=self.timer_id).first()
            row.save()
            if timer is not None:
                timer.delete()
        return row
";

fn app(views: &str, urls: &str) -> Vec<String> {
    let views = format!(
        "from django.db.models import Q\nfrom django.http import HttpResponse\nfrom django.views import generic\nfrom .forms import Own\nfrom .models import Item\n{views}"
    );
    let urls =
        format!("from django.urls import path\nfrom stock import views\nurlpatterns = [{urls}]\n");
    whole(&[
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        ("site/urls.py", &urls),
        ("stock/models.py", MODELS),
        ("stock/forms.py", FORMS),
        ("stock/views.py", &views),
    ])
}

/// A form says `kwargs.get("timer")`, and only one of its two views gives it.
#[test]
fn the_lines_of_a_form_that_wait_for_a_value_are_of_the_view_that_gives_it() {
    let gives = |line: &str| {
        format!(
            "class Add(generic.CreateView):\n    model = Item\n    form_class = Own\n    def get_form_kwargs(self):\n        kwargs = super().get_form_kwargs()\n        {line}\n        return kwargs\nclass Edit(generic.UpdateView):\n    model = Item\n    form_class = Own\n"
        )
    };
    // Another call turns the lines of `if commit` off.
    let more = "def look(request):\n    row = Own(request.POST).save(commit=False)\n    return HttpResponse(row.name)\n";
    let urls = "path('add/', views.Add.as_view()), path('edit/<int:pk>/', views.Edit.as_view())";
    let expected = [
        "GET /add/ reads timer; writes ",
        "GET /edit/<int:pk>/ reads item; writes ",
        "POST /add/ reads timer; writes item, timer",
        "POST /edit/<int:pk>/ reads item; writes item",
    ];
    for line in [
        "kwargs['timer'] = self.request.GET.get('timer')",
        "for name in ['timer']: kwargs[name] = self.request.GET.get(name)",
    ] {
        assert_eq!(app(&(gives(line) + more), urls), expected, "{line}");
    }
    let other = app(&gives("kwargs['user'] = self.request.user"), urls);
    assert_eq!(other[0], "GET /add/ reads auth_user; writes ");
    assert_eq!(other[2], "POST /add/ reads auth_user; writes item");
}

#[test]
fn a_condition_and_a_table_between_two_others_can_have_a_local_name() {
    let found = app(
        "def ready(request):\n    where = Q(name='x') & Q(shop__is_open=True)\n    return HttpResponse(Item.objects.filter(where))\ndef join(request):\n    Friend = Item.friends.through\n    Friend.objects.bulk_create([Friend(from_item_id=1, to_item_id=2)])\n    return HttpResponse()\n",
        "path('join/', views.join), path('ready/', views.ready)",
    );
    assert_eq!(
        found,
        [
            "ANY /join/ reads ; writes item_friends",
            "ANY /ready/ reads item, shop; writes "
        ]
    );
}
