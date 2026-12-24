//! 31d, "Size and speed" (D318): a Laravel app of 1 000 PHP files of about
//! 5 KB (models, services and controllers that name each other, with and
//! without a `use`) has its map in the time of the tests of D318. Since
//! release B (31e) each controller has 9 routes and 2 views. Since release
//! C (31f) each tenth file calls a web address, and each thirtieth class has
//! a schedule. The goal
//! (at most 1 second for the release build) is measured on the computer of
//! the measures of 19a.

use crate::harness::TestRepo;
use crate::{alone, map_in_time};

/// The path and the text of the file `n`: it names the class of the next
/// file with a `use`, and the class of its own namespace 60 files on with
/// none.
fn php_file(n: usize) -> (String, String) {
    let space = |n: usize| {
        let folder = ["Models", "Services", "Http\\Controllers"][n % 3];
        format!("App\\{folder}\\Area{}", n % 20)
    };
    let next = (n + 1) % 1_000;
    let near = (n + 60) % 1_020;
    let near = if near < 1_000 { near } else { n };
    let methods: String = (0..45)
        .map(|k| {
            format!(
                "    public function step{k}(string $value): string\n    {{\n        return $value . 'a text {k}';\n    }}\n\n"
            )
        })
        .collect();
    let (base, import) = if n.is_multiple_of(3) {
        (
            " extends Model",
            "use Illuminate\\Database\\Eloquent\\Model;\n",
        )
    } else {
        ("", "")
    };
    // The first two methods of a controller show its views.
    let shown = if n % 3 == 2 {
        format!(
            "    public function index()\n    {{\n        return view('item{n}.index');\n    }}\n\n    public function show()\n    {{\n        return view('item{n}.show');\n    }}\n\n"
        )
    } else {
        String::new()
    };
    let call = if n.is_multiple_of(10) {
        format!(
            "    public function fetch()\n    {{\n        return Http::get(\"https://api.area{}.dev/items/{{$this->id}}\");\n    }}\n\n",
            n % 20
        )
    } else {
        String::new()
    };
    let text = format!(
        "<?php\n\nnamespace {};\n\nuse {}\\Item{next};\n{import}\n/**\n * The item {n} of the area.\n */\nfinal class Item{n}{base}\n{{\n    public function next(Item{near} $near): Item{next}\n    {{\n        return new Item{next}($near);\n    }}\n\n{shown}{call}{methods}}}\n",
        space(n),
        space(next)
    );
    let path = format!("app/{}/Item{n}.php", space(n)[4..].replace('\\', "/"));
    (path, text)
}

/// The routes of the controllers: a resource and one more route for each,
/// in the group of its area.
fn routes() -> String {
    let mut text = String::from("<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\n");
    for area in 0..20 {
        text.push_str(&format!(
            "Route::prefix('area{area}')->group(function () {{\n"
        ));
        for n in (0..1_000).filter(|n| n % 3 == 2 && n % 20 == area) {
            let class = format!("\\App\\Http\\Controllers\\Area{area}\\Item{n}::class");
            text.push_str(&format!(
                "    Route::resource('item{n}', {class});\n    Route::get('item{n}/{{item}}/step', [{class}, 'step1']);\n"
            ));
        }
        text.push_str("});\n");
    }
    text
}

/// A schedule for each thirtieth class.
fn schedules() -> String {
    let mut text = String::from("<?php\n\nuse Illuminate\\Support\\Facades\\Schedule;\n\n");
    for n in (1..1_000).step_by(30) {
        let (path, _) = php_file(n);
        let class = path
            .trim_start_matches("app/")
            .trim_end_matches(".php")
            .replace('/', "\\");
        text.push_str(&format!(
            "Schedule::job(new \\App\\{class}())->dailyAt('03:10');\n"
        ));
    }
    text
}

#[test]
fn a_thousand_php_files_have_their_map_in_time() {
    let _alone = alone();
    let repo = TestRepo::new();
    repo.write(
        "composer.json",
        r#"{ "name": "acme/large", "type": "project", "require": { "laravel/framework": "^13.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#,
    );
    repo.write("artisan", "#!/usr/bin/env php\n<?php\n");
    repo.write(
        "config/database.php",
        "<?php\n\nreturn ['default' => 'mysql'];\n",
    );
    for n in 0..1_000 {
        let (path, text) = php_file(n);
        repo.write(&path, &text);
        if n % 3 == 2 {
            for view in ["index", "show"] {
                let view = format!("resources/views/item{n}/{view}.blade.php");
                repo.write(&view, "<h1>Item</h1>\n");
            }
        }
    }
    repo.write("routes/web.php", &routes());
    repo.write("routes/console.php", &schedules());
    repo.commit_all();
    let ran = map_in_time(&repo, "php");
    let count = |word: &str| ran.stdout.matches(word).count();
    assert_eq!(
        count("\"kind\": \"php-file\"") + count("\"kind\":\"php-file\""),
        1_000,
        "each PHP file is a part"
    );
    // Each file names the next one; 980 files name one of their namespace.
    assert_eq!(count("\"class-name\""), 1_000 + 980);
    // 333 controllers with 8 routes of `Route::resource` and one more.
    assert_eq!(count("\"laravel-route\""), 333 * 9, "each route");
    assert_eq!(count("\"laravel-view\""), 333 * 2, "each view");
    assert_eq!(
        count("\"kind\": \"laravel-schedule\"") + count("\"kind\":\"laravel-schedule\""),
        34
    );
    assert!(ran.stdout.contains("web-address:area10.dev"), "an address");
    assert!(ran.stdout.contains("database:mysql"), "the models use it");
}
