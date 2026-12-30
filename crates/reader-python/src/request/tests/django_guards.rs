//! The lines of a Django app that run only for some requests or for some rows
//! (33m, D1159, D1160): a table there belongs only to these.

use super::django_views::whole;

const MODELS: &str = "\
from django.db import models
class Shop(models.Model):
    name = models.CharField(max_length=9)
class Tag(models.Model):
    word = models.CharField(max_length=9)
class Note(models.Model):
    word = models.CharField(max_length=9)
class Item(models.Model):
    tags = models.ManyToManyField(Tag)
";

const URLS: &str = "from django.urls import path\nfrom stock import views\nurlpatterns = [path('one', views.one), path('two', views.two)]\n";

/// The tables of the two views `one` and `two`.
fn two(views: &str, signals: &str) -> [String; 2] {
    let views = format!(
        "from django.shortcuts import render\nfrom .models import Item, Note, Shop, Tag\n{views}"
    );
    let signals = format!(
        "from django.db.models.signals import m2m_changed, post_delete, post_save\nfrom django.dispatch import receiver\nfrom .models import Item, Note, Shop, Tag\n{signals}"
    );
    let found = whole(&[
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        ("site/urls.py", URLS),
        ("stock/models.py", MODELS),
        ("stock/views.py", &views),
        ("stock/signals.py", &signals),
    ]);
    let of = |name: &str| {
        let mut all = found.iter().filter_map(|line| {
            let (_, own) = line.split_once(&format!("/{name} "))?;
            Some(own.to_owned())
        });
        all.next().expect("an address")
    };
    [of("one"), of("two")]
}

fn check(views: &str, signals: &str, one: &str, other: &str) {
    assert_eq!(two(views, signals), [one, other], "{views}{signals}");
}

#[test]
fn an_argument_that_is_true_or_false() {
    let help = "def show(full=False):\n    if full:\n        Tag.objects.count()\n    else:\n        Shop.objects.count()\n    return Note.objects.count()\n";
    check(
        &format!(
            "def one(request):\n    return show()\ndef two(request):\n    return show(full=True)\n{help}"
        ),
        "",
        "reads note, shop; writes ",
        "reads note, tag; writes ",
    );
}

#[test]
fn a_parameter_that_only_one_call_gives() {
    let help = "def show(shop=None):\n    if shop is not None:\n        Tag.objects.count()\n    return Note.objects.count()\n";
    check(
        &format!(
            "def one(request):\n    return show()\ndef two(request):\n    return show(shop=request.GET['shop'])\n{help}"
        ),
        "",
        "reads note; writes ",
        "reads note, tag; writes ",
    );
}

/// The map does not know which caller gives the value: no table of it.
#[test]
fn a_value_that_only_some_callers_give() {
    let help = "def show(**kwargs):\n    if kwargs.get('shop'):\n        Tag.objects.count()\n    return Note.objects.count()\n";
    check(
        &format!(
            "def one(request):\n    return show()\ndef two(request):\n    return show(shop=request.GET['shop'])\n{help}"
        ),
        "",
        "reads note; writes ",
        "reads note; writes ",
    );
}

#[test]
fn a_new_row_and_a_row_that_was_there() {
    let views = "def one(request):\n    Shop.objects.create(name='a')\ndef two(request):\n    shop = Shop.objects.get(name='a')\n    shop.save()\n";
    check(
        views,
        "@receiver(post_save, sender=Shop)\ndef hear(sender, instance, created, **kwargs):\n    if created:\n        Tag.objects.create(word='a')\n    else:\n        Note.objects.count()\n",
        "reads ; writes shop, tag",
        "reads note, shop; writes shop",
    );
    // The part after `return` too.
    check(
        views,
        "@receiver(post_save, sender=Shop)\ndef hear(sender, instance, created, **kwargs):\n    if not created:\n        return\n    Tag.objects.create(word='a')\n",
        "reads ; writes shop, tag",
        "reads shop; writes shop",
    );
}

#[test]
fn a_function_that_hears_each_model_and_asks_which_one() {
    check(
        "def one(request):\n    Shop.objects.create(name='a')\ndef two(request):\n    Note.objects.create(word='a')\n",
        "WATCHED = [Shop]\n@receiver(post_save)\ndef hear(sender, instance, **kwargs):\n    if sender not in WATCHED:\n        return\n    Tag.objects.create(word='a')\n",
        "reads ; writes shop, tag",
        "reads ; writes note",
    );
}

#[test]
fn a_function_that_hears_a_removed_row() {
    check(
        "def one(request):\n    Shop.objects.get(name='a').delete()\ndef two(request):\n    Shop.objects.get(name='a').save()\n",
        "@receiver(post_delete, sender=Shop)\ndef hear(sender, instance, **kwargs):\n    Tag.objects.count()\n",
        "reads shop, tag; writes shop",
        "reads shop; writes shop",
    );
}

/// `commit=False` writes nothing, and `save()` of the row does it.
#[test]
fn a_form_that_does_not_save_yet() {
    let form = "from django import forms\nclass TagForm(forms.ModelForm):\n    class Meta:\n        model = Tag\n        fields = ['word']\n";
    check(
        &format!(
            "{form}def one(request):\n    form = TagForm(request.POST)\n    tag = form.save(commit=False)\n    return tag\ndef two(request):\n    form = TagForm(request.POST)\n    tag = form.save(commit=False)\n    tag.save()\n"
        ),
        "",
        "reads ; writes ",
        "reads ; writes tag",
    );
}

#[test]
fn a_query_that_asks_nothing() {
    check(
        "def one(request):\n    return Shop.objects.none()\ndef two(request):\n    return Shop.objects.select_related('x').create(name='a')\n",
        "",
        "reads ; writes ",
        "reads ; writes shop",
    );
}

/// A form asks if the table has its row, and the view knows it (D1161).
#[test]
fn a_form_for_a_new_row_and_for_a_row_that_was_there() {
    let form = "from django import forms\nclass TagForm(forms.ModelForm):\n    class Meta:\n        model = Tag\n        fields = ['word']\n    def save(self, commit=True):\n        if self.instance.pk:\n            Shop.objects.count()\n        else:\n            Note.objects.count()\n        return super().save(commit)\n";
    let view = |make: &str| {
        format!(
            "{form}def one(request):\n    form = TagForm(request.POST)\n    form.save()\ndef two(request, pk):\n    tag = Tag.objects.get(pk=pk)\n    form = TagForm(request.POST, {make})\n    form.save()\n"
        )
    };
    check(
        &view("instance=tag"),
        "",
        "reads note; writes tag",
        "reads shop, tag; writes tag",
    );
    // The code does not say if there is a row: both can run.
    check(
        &view("instance=pick(pk)"),
        "",
        "reads note; writes tag",
        "reads note, shop, tag; writes tag",
    );
}
