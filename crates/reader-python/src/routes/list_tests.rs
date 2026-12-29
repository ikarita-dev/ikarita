use std::fmt::Write;

use super::tests::items;

const SETTINGS: [(&str, &str); 3] = [
    ("site/settings/base.py", "ROOT_URLCONF = 'site.urls'\n"),
    ("site/settings/__init__.py", ""),
    ("site/__init__.py", ""),
];
const VIEWS: (&str, &str) = ("v.py", "def a(r): pass\ndef b(r): pass\ndef c(r): pass\n");

fn found(files: &[(&'static str, &'static str)]) -> Vec<String> {
    let mut all = SETTINGS.to_vec();
    all.push(VIEWS);
    all.extend(files);
    items(&all)
}

/// The code puts its list below a name in a new list with the same name: it
/// is the list before this line. Before, the reader went round until its
/// limit, and 70 addresses were 568.
#[test]
fn a_list_that_goes_into_a_new_list_with_its_name() {
    let urls = "import v\nurlpatterns = [path('a/', v.a), path('b/', v.b)]\nurlpatterns.append(path('c/', v.c))\nurlpatterns = [path('', include((urlpatterns, 'shop')))]\nurlpatterns += [path('login/', v.a)]\nif settings.CONTEXT:\n    urlpatterns = [path(settings.CONTEXT, include(urlpatterns))]\n";
    assert_eq!(
        found(&[("site/urls.py", urls)]),
        [
            "ANY /a/ v.py:1",
            "ANY /b/ v.py:2",
            "ANY /c/ v.py:3",
            "ANY /login/ v.py:1",
            "? routes whose path is not a fixed text site/urls.py:7",
        ]
    );
}

#[test]
fn a_new_value_takes_the_place_of_the_one_before() {
    let urls = "import v\nurlpatterns = [path('gone/', v.a)]\nurlpatterns = [path('a/', v.a)]\nif settings.DEBUG:\n    urlpatterns = [path('debug/', v.b)] + urlpatterns\n";
    assert_eq!(
        found(&[("site/urls.py", urls)]),
        ["ANY /a/ v.py:1", "ANY /debug/ v.py:2"]
    );
}

#[test]
fn two_lists_that_include_each_other() {
    let one = "import v\nfrom shop.urls import more\nurlpatterns = [path('a/', v.a), path('more/', include(more))]\n";
    let two = "import v\nfrom site.urls import urlpatterns\nmore = [path('b/', v.b), path('back/', include(urlpatterns))]\n";
    assert_eq!(
        found(&[
            ("site/urls.py", one),
            ("shop/__init__.py", ""),
            ("shop/urls.py", two)
        ]),
        ["ANY /a/ v.py:1", "ANY /more/b/ v.py:2"]
    );
}

#[test]
fn the_list_of_another_file_with_the_same_name() {
    let base = (
        "base/urls.py",
        "import v\nurlpatterns = [path('a/', v.a)]\n",
    );
    let init = ("base/__init__.py", "");
    let forms = [
        "import v\nfrom base.urls import urlpatterns\nurlpatterns += [path('b/', v.b)]\n",
        "import v\nfrom base.urls import *\nurlpatterns += [path('b/', v.b)]\n",
        "import v\nfrom base.urls import urlpatterns\nurlpatterns = urlpatterns + [path('b/', v.b)]\n",
        "import v\nfrom base.urls import urlpatterns as old\nurlpatterns = [path('b/', v.b), *old]\n",
        "import v\nimport base.urls\nurlpatterns = base.urls.urlpatterns + [path('b/', v.b)]\n",
    ];
    for urls in forms {
        assert_eq!(
            found(&[("site/urls.py", urls), base, init]),
            ["ANY /a/ v.py:1", "ANY /b/ v.py:2"],
            "{urls}"
        );
    }
}

/// A list deeper than the limit has a word.
#[test]
fn a_list_that_is_too_deep_says_so() {
    let mut files = vec![(
        "site/urls.py",
        "import v\nfrom r import r0\nurlpatterns = [path('b/', v.b), *r0]\n",
    )];
    let mut rows = String::from("import v\nr40 = [path('a/', v.a)]\n");
    for at in (0..40).rev() {
        writeln!(rows, "r{at} = [path('x/', include(r{}))]", at + 1).expect("a text");
    }
    files.push(("r.py", Box::leak(rows.into_boxed_str())));
    let list = found(&files);
    assert!(
        list.contains(
            &"? entries of django-route over the limit of the map requirements.txt:0".to_owned()
        ),
        "{list:?}"
    );
}
