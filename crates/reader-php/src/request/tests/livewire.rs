//! The components of Livewire (33b): from a template or a route to the class and its view.

use std::collections::BTreeSet;

use ikarita_model::{Facts, Stop};

use super::{facts_of, lines};

const LIVEWIRE: &str = r#"{ "name": "shop/shop", "require": { "laravel/framework": "^12.0", "livewire/livewire": "^3.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#;

/// A component with these methods; `folder` is the end of its namespace.
fn component(folder: &str, class: &str, body: &str) -> String {
    format!(
        "<?php\nnamespace App\\{folder};\nuse App\\Models\\Order;\nuse Livewire\\Component;\nclass {class} extends Component {{\n{body}\n}}\n"
    )
}

fn model(class: &str) -> String {
    format!(
        "<?php\nnamespace App\\Models;\nuse Illuminate\\Database\\Eloquent\\Model;\nclass {class} extends Model {{}}\n"
    )
}

fn app(files: &[(&str, &str)]) -> Facts {
    let mut all = vec![("artisan", ""), ("composer.json", LIVEWIRE)];
    all.extend(files);
    facts_of(&all)
}

/// The files that a route reaches by its sure steps, and by the others
/// only; without the file of the routes.
fn reached(facts: &Facts, label: &str) -> (Vec<String>, Vec<String>) {
    let start = facts.starts.iter().find(|start| start.label == label);
    let start = start
        .and_then(|start| start.to.clone())
        .expect("a route with a start");
    let walk = |sure: bool| {
        let mut seen: BTreeSet<Stop> = BTreeSet::new();
        let mut front = vec![start.clone()];
        while let Some(at) = front.pop() {
            if seen.insert(at.clone()) {
                let next = facts.steps.iter();
                let next = next.filter(|step| step.from == at && (step.sure || !sure));
                front.extend(next.map(|step| step.to.clone()));
            }
        }
        seen.into_iter()
            .map(|stop| stop.path)
            .collect::<BTreeSet<_>>()
    };
    let sure = walk(true);
    let rest = walk(false).difference(&sure).cloned().collect();
    (sure.into_iter().collect(), rest)
}

fn texts(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn a_tag_of_livewire_leads_to_the_class_and_its_view() {
    // The folder of Livewire 3 and 4, then the one of Livewire 2.
    for (folder, space) in [
        ("app/Livewire", "Livewire"),
        ("app/Http/Livewire", "Http\\Livewire"),
    ] {
        let like = component(
            space,
            "LikeOrder",
            " public function like() { Order::first(); }",
        );
        let row = component(
            &format!("{space}\\Orders"),
            "TableRow",
            " public function render() { return view('rows.one'); }",
        );
        let (like_path, row_path) = (
            format!("{folder}/LikeOrder.php"),
            format!("{folder}/Orders/TableRow.php"),
        );
        let order = model("Order");
        let facts = app(&[
            (
                "routes/web.php",
                "<?php\nRoute::view('/', 'home');\nRoute::view('/about', 'about');\n",
            ),
            (
                "resources/views/home.blade.php",
                "<livewire:like-order :order=\"$order\" />\n@livewire('orders.table-row', ['a' => 1])\n",
            ),
            ("resources/views/about.blade.php", ""),
            ("resources/views/livewire/like-order.blade.php", ""),
            ("resources/views/rows/one.blade.php", ""),
            (&like_path, &like),
            (&row_path, &row),
            ("app/Models/Order.php", &order),
        ]);
        let (sure, rest) = reached(&facts, "GET /");
        assert_eq!(
            sure,
            texts(&[
                &like_path,
                &row_path,
                "resources/views/home.blade.php",
                "resources/views/livewire/like-order.blade.php",
                "resources/views/rows/one.blade.php",
            ])
        );
        // The page does not run `like` before a person clicks.
        assert_eq!(rest, ["app/Models/Order.php"]);
        assert_eq!(
            reached(&facts, "GET /about").0,
            ["resources/views/about.blade.php"]
        );
        let views = "template-folder:resources/views";
        let found = lines(&facts);
        for line in [
            format!("includes-template {views} -> php-file:{like_path} (like-order:Some(1))"),
            format!("includes-template {views} -> php-file:{row_path} (orders.table-row:Some(2))"),
            format!(
                "shows-page php-file:{like_path} -> {views}/livewire (livewire/like-order.blade.php:Some(5))"
            ),
        ] {
            assert!(found.contains(&line), "{line}\n{found:#?}");
        }
    }
}

#[test]
fn a_registered_name_and_a_class_name_lead_to_the_class() {
    let chart = "<?php\nnamespace App\\Charts;\nuse Livewire\\Component;\nclass Sales extends Component { function render() { return view('charts.sales'); } }\n";
    let facts = app(&[
        ("routes/web.php", "<?php\nRoute::view('/', 'home');\n"),
        (
            "resources/views/home.blade.php",
            "<livewire:sales-chart/>\n@livewire(\\App\\Livewire\\Menu::class)\n",
        ),
        ("resources/views/charts/sales.blade.php", ""),
        ("app/Charts/Sales.php", chart),
        ("app/Livewire/Menu.php", &component("Livewire", "Menu", "")),
        (
            "app/Providers/AppServiceProvider.php",
            "<?php\nnamespace App\\Providers;\nuse App\\Charts\\Sales;\nuse Livewire\\Livewire;\nclass AppServiceProvider {\n public function boot() {\n  if (true) { Livewire::component('sales-chart', Sales::class); }\n }\n}\n",
        ),
    ]);
    assert_eq!(
        reached(&facts, "GET /").0,
        [
            "app/Charts/Sales.php",
            "app/Livewire/Menu.php",
            "resources/views/charts/sales.blade.php",
            "resources/views/home.blade.php",
        ]
    );
}

#[test]
fn a_component_with_its_code_in_the_blade_file_is_that_file() {
    let code =
        "<?php\nuse Livewire\\Component;\nnew class extends Component {};\n?>\n<div></div>\n";
    let page = "<?php\nuse Livewire\\Component;\nnew class extends Component {};\n?>\n<livewire:badge />\n<livewire:pages::parts.form />\n<livewire:post.create />\n";
    let order = model("Order");
    let facts = app(&[
        ("app/Models/Order.php", &order),
        (
            "routes/web.php",
            "<?php\nRoute::livewire('/profile', 'pages::profile')->name('profile');\nVolt::route('/orders', 'orders.index');\n",
        ),
        ("resources/views/pages/profile.blade.php", page),
        ("resources/views/pages/parts/form.blade.php", code),
        ("resources/views/components/⚡badge.blade.php", code),
        ("resources/views/components/post/⚡create/create.php", code),
        (
            "resources/views/components/post/⚡create/create.blade.php",
            "",
        ),
        ("resources/views/livewire/orders/index.blade.php", code),
        // A template with no code is no component.
        ("resources/views/components/badge.blade.php", "<b></b>"),
    ]);
    assert_eq!(
        reached(&facts, "GET /profile").0,
        [
            "resources/views/components/post/⚡create/create.blade.php",
            "resources/views/components/⚡badge.blade.php",
            "resources/views/pages/parts/form.blade.php",
            "resources/views/pages/profile.blade.php",
        ]
    );
    assert_eq!(
        reached(&facts, "GET /orders").0,
        ["resources/views/livewire/orders/index.blade.php"]
    );
}

#[test]
fn a_route_can_show_a_component() {
    let index = component(
        "Livewire\\Orders",
        "Index",
        " public function mount() { Order::first(); }\n public function render() { return view('livewire.orders'); }",
    );
    let cart = component("Livewire", "Cart", " public function mount() {}");
    let order = model("Order");
    let facts = app(&[
        (
            "routes/web.php",
            "<?php\nuse App\\Livewire\\Cart;\nRoute::livewire('/orders', 'orders');\nRoute::get('/cart', Cart::class);\nRoute::livewire('/basket', Cart::class);\nRoute::livewire('/gone', 'gone');\n",
        ),
        ("app/Livewire/Orders/Index.php", &index),
        ("app/Livewire/Cart.php", &cart),
        ("app/Models/Order.php", &order),
        ("resources/views/livewire/orders.blade.php", ""),
        ("resources/views/livewire/cart.blade.php", ""),
    ]);
    // `mount` runs before the page shows.
    assert_eq!(
        reached(&facts, "GET /orders").0,
        [
            "app/Livewire/Orders/Index.php",
            "app/Models/Order.php",
            "resources/views/livewire/orders.blade.php",
        ]
    );
    for label in ["GET /cart", "GET /basket"] {
        assert_eq!(
            reached(&facts, label).0,
            [
                "app/Livewire/Cart.php",
                "resources/views/livewire/cart.blade.php"
            ],
            "{label}"
        );
    }
    let mut pages: Vec<(&str, Option<&str>)> = facts
        .parts
        .iter()
        .flat_map(|part| &part.entry_points)
        .map(|entry| (entry.label.as_str(), entry.page.as_deref()))
        .collect();
    pages.sort_unstable();
    assert_eq!(
        pages,
        [
            ("GET /basket", Some("livewire/cart.blade.php")),
            ("GET /cart", Some("livewire/cart.blade.php")),
            ("GET /gone", None),
            ("GET /orders", Some("livewire/orders.blade.php")),
        ]
    );
}

#[test]
fn a_name_that_the_code_makes_gives_nothing_and_the_list_says_it() {
    let row = component("Livewire", "Row", "");
    let files = [
        ("routes/web.php", "<?php\nRoute::view('/', 'home');\n"),
        (
            "resources/views/home.blade.php",
            "<livewire:dynamic-component :is=\"$name\" />\n@livewire('row' . $kind)\n@livewire($name)\n{{-- <livewire:row /> --}}\n@livewireStyles\n",
        ),
        ("app/Livewire/Row.php", row.as_str()),
    ];
    let facts = app(&files);
    assert_eq!(
        reached(&facts, "GET /"),
        (
            vec!["resources/views/home.blade.php".to_owned()],
            Vec::new()
        )
    );
    let said = |facts: &Facts| facts.not_followed[0].text.contains("Livewire");
    assert!(said(&facts));
    let mut without = vec![("artisan", ""), ("composer.json", super::LARAVEL)];
    without.extend(files);
    assert!(!said(&facts_of(&without)));
}

/// The stations of an app with these routes, and with a page that shows a
/// component.
fn answers(folder: &str, routes: &str, page: &str) -> Vec<String> {
    let space = folder.trim_start_matches("app/").replace('/', "\\");
    let paths = ["Orders/ListOrders", "Orders/OrderRow", "Sales/Total"];
    let classes = paths.map(|path| {
        let (below, class) = path.split_once('/').expect("a folder");
        let body = " public function render() { return Order::all(); }";
        let code = component(&format!("{space}\\{below}"), class, body);
        (format!("{folder}/{path}.php"), code)
    });
    let order = model("Order");
    let shop = "<?php\nnamespace App\\Http\\Controllers;\nclass ShopController {\n public function index() { return view('home'); }\n}\n";
    let mut files = vec![
        ("routes/web.php", routes),
        ("app/Models/Order.php", order.as_str()),
        ("app/Http/Controllers/ShopController.php", shop),
        ("resources/views/home.blade.php", page),
    ];
    let own = classes.iter();
    files.extend(own.map(|(path, code)| (path.as_str(), code.as_str())));
    let all = super::stations(&app(&files)).into_iter();
    all.filter(|own| own.ends_with(" Answer")).collect()
}

const SHOP: &str =
    "<?php\nRoute::get('/', [App\\Http\\Controllers\\ShopController::class, 'index']);\n";

#[test]
fn the_components_answer_beside_the_controllers_when_something_runs_one() {
    for folder in ["app/Livewire", "app/Http/Livewire"] {
        let controllers = "php-folder:app/Http/Controllers Answer".to_owned();
        let components = format!("php-folder:{folder} Answer");
        // A page shows a component.
        let shown = answers(folder, SHOP, "@livewire('sales.total')\n");
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(shown.contains(&controllers) && shown.contains(&components));
        // No route and no page has one: the map does not guess.
        assert_eq!(answers(folder, SHOP, "<p>shop</p>\n"), [controllers]);
        // The routes run only components of one folder: all of them answer.
        let space = folder.trim_start_matches("app/").replace('/', "\\");
        let routes = format!(
            "<?php\nRoute::get('/', App\\{space}\\Orders\\ListOrders::class);\nRoute::get('/row', App\\{space}\\Orders\\OrderRow::class);\n"
        );
        assert_eq!(
            answers(folder, &routes, "@livewire('sales.total')\n"),
            [components]
        );
    }
}
