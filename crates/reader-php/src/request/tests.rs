use ikarita_model::{Facts, Station, UsesTarget};

use crate::child::PhpFiles;
use crate::{facts, run};

const LARAVEL: &str = r#"{ "name": "shop/shop", "require": { "laravel/framework": "^12.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#;
const CAKE: &str = r#"{ "name": "shop/shop", "require": { "cakephp/cakephp": "^5.0" }, "autoload": { "psr-4": { "App\\": "src/" } } }"#;

fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = PhpFiles::in_memory(files);
    let found = run::run(&repo, &mut memory).expect("a run");
    facts::facts(&repo, &found, &mut memory).expect("the facts")
}

fn stations(facts: &Facts) -> Vec<String> {
    let name = |station: &Station| format!("{station:?}");
    facts
        .parts
        .iter()
        .filter(|part| !part.stations.is_empty())
        .map(|part| {
            let list: Vec<String> = part.stations.iter().map(name).collect();
            format!("{} {}", part.name, list.join("+"))
        })
        .collect()
}

/// The relations of the facts of a request: `from -> to (name)`.
fn lines(facts: &Facts) -> Vec<String> {
    let mut found: Vec<String> = facts
        .uses
        .iter()
        .filter(|item| item.fact.is_of_request())
        .map(|item| {
            let UsesTarget::Part(to) = &item.target else {
                return String::new();
            };
            let word = item.fact.as_str();
            let name = item.name.as_deref().unwrap_or_default();
            format!(
                "{word} {} -> {to} ({name}:{:?})",
                item.from, item.place.line
            )
        })
        .collect();
    found.sort();
    found
}

fn parents(facts: &Facts, kinds: &[&str]) -> Vec<String> {
    facts
        .parts
        .iter()
        .filter(|part| kinds.contains(&part.kind.as_str()))
        .map(|part| {
            let up = part.parent.as_ref().map_or("-", |up| up.as_str());
            format!(
                "{} in {up} as {}: {}",
                part.name,
                part.label,
                part.own_files.join(" ")
            )
        })
        .collect()
}

#[test]
fn the_path_of_a_request_in_a_cakephp_app() {
    let facts = facts_of(&[
        ("bin/cake.php", ""),
        ("composer.json", CAKE),
        (
            "config/routes.php",
            "<?php\nreturn function ($routes) {\n$routes->scope('/', function ($builder) {\n$builder->connect('/orders', ['controller' => 'Orders', 'action' => 'index']);\n$builder->connect('/orders/old', ['controller' => 'Orders', 'action' => 'old']);\n});\n};\n",
        ),
        (
            "config/app.php",
            "<?php\nreturn ['Shop' => ['name' => 'x']];\n",
        ),
        ("config/constants.php", "<?php\ndefine('PAGE_SIZE', 20);\n"),
        ("config/schema/orders.sql", ""),
        ("config/Migrations/1_a.php", "<?php\n"),
        (
            "src/Controller/OrdersController.php",
            "<?php\nnamespace App\\Controller;\nclass OrdersController extends AppController {\n public function index() { $x = PAGE_SIZE; }\n public function old() {\n  return $this->render('list');\n }\n}\n",
        ),
        (
            "src/Controller/AppController.php",
            "<?php\nnamespace App\\Controller;\nuse Cake\\Controller\\Controller;\nclass AppController extends Controller {}\n",
        ),
        (
            "src/Model/Table/BaseTable.php",
            "<?php\nnamespace App\\Model\\Table;\nuse Cake\\ORM\\Table;\nclass BaseTable extends Table {}\n",
        ),
        (
            "src/Model/Table/OrdersTable.php",
            "<?php\nnamespace App\\Model\\Table;\nuse Cake\\Core\\Configure;\nclass OrdersTable extends BaseTable { function a() { Configure::read('Shop.name'); } }\n",
        ),
        (
            "src/Mailer/OrderMailer.php",
            "<?php\nnamespace App\\Mailer;\nuse Cake\\Mailer\\Mailer;\nclass OrderMailer extends Mailer {\n function paid() { $this->viewBuilder()->setTemplate('paid'); }\n}\n",
        ),
        (
            "templates/Orders/index.php",
            "<?php $this->extend('/Common/page'); ?>\n<?= $this->element('menu') ?>\n",
        ),
        (
            "templates/Orders/list.php",
            "<?= $this->Html->script(['orders', 'gone']) ?>\n",
        ),
        ("templates/Common/page.php", ""),
        ("templates/element/menu.php", ""),
        ("templates/email/html/paid.php", ""),
        ("webroot/index.php", "<?php\n"),
        ("webroot/js/orders.js", ""),
    ]);
    assert_eq!(
        stations(&facts),
        [
            "php-folder:src/Controller Answer",
            "php-folder:src/Model Data",
            "route-file:config/routes.php WayIn",
            "static-folder:webroot Browser",
            "template-folder:templates Page",
        ]
    );
    let controller = "php-file:src/Controller/OrdersController.php";
    assert_eq!(
        lines(&facts),
        [
            "includes-template template-folder:templates/Orders -> template-folder:templates/Common (Common/page.php:Some(1))".to_owned(),
            "includes-template template-folder:templates/Orders -> template-folder:templates/element (element/menu.php:Some(2))".to_owned(),
            "loads-script template-folder:templates/Orders -> static-folder:webroot (js/orders.js:Some(1))".to_owned(),
            format!("runs-route route-file:config/routes.php -> {controller} (GET /orders:Some(4))").replace("GET", "ANY"),
            "sends-mail php-file:src/Mailer/OrderMailer.php -> template-folder:templates/email/html (email/html/paid.php:Some(5))".to_owned(),
            format!("shows-page {controller} -> template-folder:templates/Orders (Orders/index.php:Some(4))"),
            format!("uses-setting {controller} -> config-folder:config (config/constants.php:Some(4))"),
            "uses-setting php-file:src/Model/Table/OrdersTable.php -> config-folder:config (config/app.php:Some(4))".to_owned(),
        ]
    );
    assert_eq!(
        parents(&facts, &["config-folder", "route-file"]),
        [
            "config-folder:config in php-app:. as config: config/app.php config/constants.php config/schema/orders.sql",
            "route-file:config/routes.php in config-folder:config as routes.php: config/routes.php",
        ]
    );
    // The page of each route: the view of its name, or the one that the
    // code names.
    let pages: Vec<(&str, Option<&str>)> = facts
        .parts
        .iter()
        .flat_map(|part| &part.entry_points)
        .map(|entry| (entry.label.as_str(), entry.page.as_deref()))
        .collect();
    assert_eq!(
        pages,
        [
            ("ANY /orders", Some("Orders/index.php")),
            ("ANY /orders/old", Some("Orders/list.php")),
        ]
    );
}

#[test]
fn the_path_of_a_request_in_a_laravel_app() {
    let facts = facts_of(&[
        ("artisan", ""),
        ("composer.json", LARAVEL),
        ("config/shop.php", "<?php\nreturn ['size' => 3];\n"),
        (
            "routes/web.php",
            "<?php\nuse App\\Http\\Controllers\\OrderController;\nRoute::view('/', 'home');\nRoute::get('/orders/{id}', [OrderController::class, 'show']);\nRoute::get('/api', fn () => 1);\n",
        ),
        (
            "app/Http/Controllers/OrderController.php",
            "<?php\nnamespace App\\Http\\Controllers;\nclass OrderController {\n function show() { config('shop.size'); return view('orders.show'); }\n}\n",
        ),
        (
            "app/Models/Order.php",
            "<?php\nnamespace App\\Models;\nuse Illuminate\\Database\\Eloquent\\Model;\nclass Order extends Model {}\n",
        ),
        (
            "resources/views/home.blade.php",
            "{{-- @include('gone')\n @include('gone') --}}\n<x-card.small />\n<script src=\"{{ asset('js/a.js') }}\"></script>\n",
        ),
        (
            "resources/views/orders/show.blade.php",
            "@extends('layouts.app')\n@includeWhen($a, 'orders.row')\n",
        ),
        ("resources/views/orders/row.blade.php", ""),
        (
            "resources/views/layouts/app.blade.php",
            "<link href=\"/css/a.css?v=1\">",
        ),
        ("resources/views/components/card/small.blade.php", ""),
        ("resources/views/vendor/mail/a.blade.php", ""),
        ("public/index.php", "<?php\n"),
        ("public/js/a.js", ""),
        ("public/css/a.css", ""),
    ]);
    assert_eq!(
        stations(&facts),
        [
            "php-folder:app/Http/Controllers Answer",
            "php-folder:app/Models Data",
            "route-file:routes WayIn",
            "static-folder:public Browser",
            "template-folder:resources/views Page",
        ]
    );
    let (views, controller) = (
        "template-folder:resources/views",
        "php-file:app/Http/Controllers/OrderController.php",
    );
    assert_eq!(
        lines(&facts),
        [
            format!(
                "includes-template {views} -> {views}/components/card (components/card/small.blade.php:Some(3))"
            ),
            format!(
                "includes-template {views}/orders -> {views}/layouts (layouts/app.blade.php:Some(1))"
            ),
            format!("loads-script {views} -> static-folder:public (js/a.js:Some(4))"),
            format!("loads-script {views}/layouts -> static-folder:public (css/a.css:Some(1))"),
            format!("runs-route route-file:routes -> {controller} (GET /orders/{{id}}:Some(4))"),
            format!("shows-page {controller} -> {views}/orders (orders/show.blade.php:Some(4))"),
            format!("shows-page route-file:routes -> {views} (home.blade.php:Some(3))"),
            format!("uses-setting {controller} -> config-folder:config (config/shop.php:Some(4))"),
        ]
    );
    // A copied template of a package is no part.
    assert!(
        !facts
            .parts
            .iter()
            .any(|part| part.name.as_str().contains("vendor"))
    );
}

#[test]
fn an_app_with_no_route_has_no_way_in_and_says_it() {
    let facts = facts_of(&[
        ("artisan", ""),
        ("composer.json", LARAVEL),
        (
            "app/Http/Controllers/OrderController.php",
            "<?php\nnamespace App\\Http\\Controllers;\nclass OrderController {}\n",
        ),
    ]);
    assert_eq!(stations(&facts), Vec::<String>::new());
    let texts = facts.not_looked_for.iter();
    let said = texts.filter(|entry| entry.text == ikarita_model::NO_WAY_IN);
    assert_eq!(said.count(), 1);
}

mod livewire;
mod places;
