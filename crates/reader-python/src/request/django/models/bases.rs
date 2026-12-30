//! The classes of the packages that make a class of an app a model (D1154).

use super::super::super::code::{Code, Id};
use super::super::classes::Classes;
use super::last;

/// The packages whose classes are models, or have one above them.
const PACKAGES: [&str; 12] = [
    "django",
    "django_extensions",
    "django_softdelete",
    "model_utils",
    "modelcluster",
    "mptt",
    "polymorphic",
    "safedelete",
    "simple_history",
    "taggit",
    "treebeard",
    "wagtail",
];

/// The last names of the classes that make a model.
const BASES: [&str; 25] = [
    "AbstractBaseUser",
    "AbstractEmailForm",
    "AbstractFormField",
    "AbstractImage",
    "AbstractRendition",
    "AbstractUser",
    "AL_Node",
    "ClusterableModel",
    "CommonGenericTaggedItemBase",
    "GenericTaggedItemBase",
    "GenericUUIDTaggedItemBase",
    "ItemBase",
    "MP_Node",
    "MPTTModel",
    "Model",
    "NS_Node",
    "Orderable",
    "Page",
    "PolymorphicModel",
    "SafeDeleteModel",
    "SoftDeleteModel",
    "TagBase",
    "TaggedItemBase",
    "TimeFramedModel",
    "TimeStampedModel",
];

/// The models of the packages of Django that the code of an app names often.
pub(super) const OUTSIDE: [(&str, &str); 7] = [
    ("django.contrib.auth.models.User", "auth_user"),
    ("django.contrib.auth.models.Group", "auth_group"),
    ("django.contrib.auth.models.Permission", "auth_permission"),
    (
        "django.contrib.contenttypes.models.ContentType",
        "django_content_type",
    ),
    ("django.contrib.sessions.models.Session", "django_session"),
    ("django.contrib.sites.models.Site", "django_site"),
    ("rest_framework.authtoken.models.Token", "authtoken_token"),
];

/// True for a class whose objects are rows, also when it makes no table.
pub(super) fn is_model(code: &Code<'_>, classes: &Classes, class: Id) -> bool {
    let line = classes.line(code, class);
    line.outside.iter().any(|full| {
        let package = full.split('.').next().unwrap_or_default();
        PACKAGES.contains(&package) && BASES.contains(&last(full))
    })
}

/// True when a package gives the class a `delete` that keeps the row.
pub(super) fn is_soft(code: &Code<'_>, classes: &Classes, class: Id) -> bool {
    let line = classes.line(code, class);
    let mut all = line.outside.iter();
    all.any(|full| ["SafeDeleteModel", "SoftDeleteModel"].contains(&last(full)))
}
