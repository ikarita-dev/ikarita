//! The path of a request in a Django app (33m): the names of the tables, what
//! is a read and a write, and each form that must give nothing.

use super::{facts_in, starts, steps, tables};

const MODELS: &str = "\
from django.conf import settings
from django.db import models
class Dated(models.Model):
    made = models.DateTimeField()
    by = models.ForeignKey(settings.AUTH_USER_MODEL, models.SET_NULL, null=True)
    class Meta:
        abstract = True
    def touch(self):
        self.save()
class Shop(Dated):
    name = models.CharField(max_length=9)
    class Meta:
        db_table = 'shops'
class Tag(models.Model):
    word = models.CharField(max_length=9)
class ItemRows(models.QuerySet):
    def cheap(self):
        return self.filter(shop__name='x')
class Item(Dated):
    shop = models.ForeignKey(Shop, models.CASCADE, related_name='items')
    tags = models.ManyToManyField(Tag)
    objects = ItemRows.as_manager()
    def owner_name(self):
        return self.shop.name
class Old(Item):
    class Meta:
        proxy = True
class Note(models.Model):
    item = models.OneToOneField(Item, on_delete=models.CASCADE)
";

const VIEWS: &str = "\
from django.shortcuts import get_object_or_404
from django.contrib.auth import login as sign_in
from django.contrib.auth.decorators import login_required
from .models import Item, Note, Old, Shop, Tag
def home(request, pk):
";

/// The uses of one view with these lines, each table one time.
fn uses(views: &str) -> Vec<String> {
    let facts = facts_in(&[
        ("requirements.txt", "django\n"),
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        (
            "site/urls.py",
            "from django.urls import path\nfrom stock import views\nurlpatterns = [path('home', views.home)]\n",
        ),
        ("stock/__init__.py", ""),
        ("stock/models.py", MODELS),
        ("stock/views.py", views),
    ]);
    let all = tables(&facts).into_iter();
    all.map(|own| {
        let own = own.replace("stock/views.py:home ", "");
        let own = own.replace("stock/models.py:", "");
        own.split(" :").next().unwrap_or_default().to_owned()
    })
    .collect()
}

fn check(cases: &[(&str, &[&str])]) {
    for (code, expected) in cases {
        let mut found = uses(&format!("{VIEWS}{code}"));
        found.dedup();
        assert_eq!(&found, expected, "{code}");
    }
}

#[test]
fn a_query_and_its_joins() {
    check(&[
        ("    return Shop.objects.count()\n", &["reads shops"]),
        ("    return list(Tag.objects.all())\n", &["reads stock_tag"]),
        ("    return Old.objects.first()\n", &["reads stock_item"]),
        (
            "    return Item.objects.select_related('shop')\n",
            &["reads shops", "reads stock_item"],
        ),
        // The key is in the row of the item.
        (
            "    return Item.objects.filter(shop=pk)\n",
            &["reads stock_item"],
        ),
        (
            "    return Item.objects.filter(shop__name=pk)\n",
            &["reads shops", "reads stock_item"],
        ),
        (
            "    return Item.objects.exclude(tags=pk)\n",
            &["reads stock_item", "reads stock_item_tags"],
        ),
        (
            "    return Shop.objects.filter(items__made=pk)\n",
            &["reads shops", "reads stock_item"],
        ),
        (
            "    return get_object_or_404(Note, pk=pk)\n",
            &["reads stock_note"],
        ),
    ]);
}

#[test]
fn a_relation_of_a_row() {
    check(&[
        (
            "    item = Item.objects.get(pk=pk)\n    return item.shop_id\n",
            &["reads stock_item"],
        ),
        (
            "    item = Item.objects.get(pk=pk)\n    return item.shop.name\n",
            &["reads shops", "reads stock_item"],
        ),
        (
            "    for item in Item.objects.all()[:3]:\n        print(item.note)\n",
            &["reads stock_item", "reads stock_note"],
        ),
        (
            "    shop = Shop.objects.get(pk=pk)\n    return shop.items.all()\n",
            &["reads shops", "reads stock_item"],
        ),
        ("    return request.user.email\n", &["reads auth_user"]),
    ]);
}

#[test]
fn what_writes_a_table() {
    check(&[
        ("    Tag.objects.create(word='a')\n", &["writes stock_tag"]),
        ("    Tag(word='a').save()\n", &["writes stock_tag"]),
        (
            "    tag, is_new = Tag.objects.get_or_create(word='a')\n",
            &["reads stock_tag", "writes stock_tag"],
        ),
        (
            "    Tag.objects.filter(word='a').update(word='b')\n",
            &["writes stock_tag"],
        ),
        // Only the table between the two has a new row.
        (
            "    item = Item.objects.get(pk=pk)\n    item.tags.add(pk)\n",
            &["reads stock_item", "writes stock_item_tags"],
        ),
        ("    sign_in(request, pk)\n", &["writes auth_user"]),
    ]);
}

#[test]
fn what_is_no_use() {
    check(&[
        // Django writes only at `save()`.
        (
            "    tag = Tag.objects.get(pk=pk)\n    tag.word = 'b'\n",
            &["reads stock_tag"],
        ),
        ("    tag = Tag(word='a')\n", &[]),
        ("    names = set()\n    names.add('a')\n", &[]),
        ("    pk.delete(save=False)\n", &[]),
    ]);
}

#[test]
fn a_removed_row_takes_others_with_it() {
    check(&[(
        "    Shop.objects.get(pk=pk).delete()\n",
        &[
            "Item.shop on delete reads stock_item",
            "Item.shop on delete writes stock_item",
            "Item.tags on delete writes stock_item_tags",
            "Note.item on delete reads stock_note",
            "Note.item on delete writes stock_note",
            "reads shops",
            "writes shops",
        ],
    )]);
}

/// The method of a base has the table of the object that the view has.
#[test]
fn a_method_of_a_base_and_of_a_queryset() {
    check(&[
        (
            "    Item.objects.get(pk=pk).touch()\n",
            &["reads stock_item", "writes stock_item"],
        ),
        (
            "    return Item.objects.cheap()\n",
            &[
                "ItemRows.cheap reads shops",
                "ItemRows.cheap reads stock_item",
            ],
        ),
        (
            "    return Item.objects.get(pk=pk).owner_name()\n",
            &["Item.owner_name reads shops", "reads stock_item"],
        ),
    ]);
}

#[test]
fn a_parameter_has_the_type_of_its_calls() {
    let help = "def drop(row):\n    row.delete()\n";
    let one = format!("{VIEWS}    drop(Tag.objects.get(pk=pk))\n{help}");
    assert_eq!(
        uses(&one),
        [
            "Item.tags on delete writes stock_item_tags",
            "stock/views.py:drop writes stock_tag",
            "reads stock_tag",
        ]
    );
    // Two calls that do not agree give no table.
    let two = format!("{VIEWS}    drop(Tag.objects.get(pk=pk))\n    drop(Shop())\n{help}");
    assert_eq!(uses(&two), ["reads stock_tag"]);
}

/// `is_valid()` runs the checks of the form, and `save()` writes its model.
#[test]
fn a_form_that_a_view_uses() {
    let form = "\
from django import forms
class TagForm(forms.ModelForm):
    class Meta:
        model = Tag
    def clean_word(self):
        return Note.objects.count()
    def help(self):
        return Shop.objects.count()
";
    let lines = "    form = TagForm(request.POST)\n    if form.is_valid():\n        form.save()\n";
    assert_eq!(
        uses(&format!("{VIEWS}{lines}{form}")),
        [
            "stock/views.py:TagForm.clean_word reads stock_note",
            "writes stock_tag",
        ]
    );
}

#[test]
fn a_signal_is_a_step() {
    let views = "\
from django.db.models.signals import post_save
from django.dispatch import receiver
from .models import Note, Shop, Tag
def home(request):
    Tag().save()
@receiver(post_save, sender=Tag)
def of_tag(sender, instance, **kwargs):
    Note.objects.count()
@receiver(post_save, sender=Shop)
def of_shop(sender, instance, **kwargs):
    Shop.objects.count()
@receiver(post_save)
def of_each(sender, instance, **kwargs):
    pass
";
    let facts = facts_in(&[
        ("requirements.txt", "django\n"),
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        (
            "site/urls.py",
            "from django.urls import include, path\nurlpatterns = [path('api/', include('stock.urls'))]\n",
        ),
        (
            "stock/urls.py",
            "from django.urls import path\nfrom . import views\nurlpatterns = [path('home', views.home)]\n",
        ),
        ("stock/__init__.py", ""),
        ("stock/models.py", MODELS),
        ("stock/views.py", views),
    ]);
    assert_eq!(
        starts(&facts),
        ["ANY /api/home in site/urls.py to stock/views.py:home"]
    );
    assert_eq!(
        steps(&facts),
        [
            "stock/views.py:home > stock/views.py:of_each",
            "stock/views.py:home > stock/views.py:of_tag",
        ]
    );
    assert_eq!(
        tables(&facts),
        [
            "stock/views.py:home writes stock_tag :5",
            "stock/views.py:of_tag reads stock_note :8",
        ]
    );
}
