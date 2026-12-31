//! Laravel, CakePHP and Symfony.

use super::{Files, SIZE, add, after, each, ends_with, others};

fn laravel() -> Files {
    let mut files = Files::new();
    add(
        &mut files,
        "composer.json",
        r#"{"require":{"laravel/framework":"^9.0","livewire/livewire":"^2.10"},"autoload":{"psr-4":{"App\\":"app/"}}}"#,
    );
    add(&mut files, "artisan", "<?php");
    files
}

#[test]
fn properties_that_follow_each_other_in_laravel() {
    let mut files = laravel();
    let fields = each(|own| {
        let from = others(own, " ?? ", |other| format!("$this->p{other}"));
        let next = after(own, 1);
        format!(
            "public $p{own};\npublic function m{own}($v) {{ $this->p{own} = {from}; return $this->m{next}($this->p{next}); }}\n"
        )
    });
    add(
        &mut files,
        "app/Http/Livewire/Form.php",
        format!(
            "<?php namespace App\\Http\\Livewire; use Livewire\\Component; class Form extends Component {{ {fields} public function render() {{ $this->p1->x(); return view('form'); }} }}"
        ),
    );
    add(
        &mut files,
        "routes/web.php",
        "<?php use Illuminate\\Support\\Facades\\Route; Route::get('/form', App\\Http\\Livewire\\Form::class);",
    );
    ends_with("laravel, one class", &files, "/form");
}

#[test]
fn classes_and_views_that_use_each_other_in_laravel() {
    let mut files = laravel();
    let mut routes = "<?php use Illuminate\\Support\\Facades\\Route;\n".to_owned();
    for own in 0..SIZE {
        let next = after(own, 1);
        routes += &format!("require __DIR__.'/r{own}.php';\n");
        add(
            &mut files,
            format!("routes/r{own}.php"),
            format!(
                "<?php use Illuminate\\Support\\Facades\\Route; {} Route::get('/r{own}', [App\\Http\\Controllers\\C{own}::class, 'show']);",
                each(|other| format!("require __DIR__.'/r{other}.php';\n"))
            ),
        );
        add(
            &mut files,
            format!("app/Http/Controllers/C{own}.php"),
            format!(
                "<?php namespace App\\Http\\Controllers; use App\\Services\\S{own}; use App\\Models\\M{own}; class C{own} extends C{next} {{ function show(S{own} $s) {{ $s->go(1); M{own}::s1()->get(); (new M{own})->v1(); return view('v{own}'); }} }}"
            ),
        );
        let gives = others(own, " ?? ", |other| format!("$x{other}"));
        let given = others(own, ", ", |other| format!("private S{other} $s{other}"));
        let calls = others(own, " ", |other| {
            format!("$x{other} = $this->s{other}->go($q);")
        });
        add(
            &mut files,
            format!("app/Services/S{own}.php"),
            format!(
                "<?php namespace App\\Services; class S{own} extends S{next} {{ use T{own}; public function __construct({given}) {{}} public function go($q) {{ {calls} return {gives}; }} }}"
            ),
        );
        add(
            &mut files,
            format!("app/Services/T{own}.php"),
            format!("<?php namespace App\\Services; trait T{own} {{ use T{next}; }}"),
        );
        let relations = each(|other| {
            let far = after(other, 2);
            format!(
                "function r{other}() {{ return $this->belongsTo(M{other}::class); }} function v{other}() {{ $a = $this->r{other}->v{far}(); $a->save(); return $this->v{far}()->where('a', 1); }} function scopeS{other}($q) {{ return $this->s{far}($q->s{next}()); }}\n"
            )
        });
        add(
            &mut files,
            format!("app/Models/M{own}.php"),
            format!(
                "<?php namespace App\\Models; use Illuminate\\Database\\Eloquent\\Model; class M{own} extends Model {{ {relations} }}"
            ),
        );
        let shows = each(|other| format!("@include('v{other}')\n<x-c{other}/>\n"));
        add(
            &mut files,
            format!("resources/views/v{own}.blade.php"),
            format!("@extends('v{next}')\n{shows}"),
        );
        add(
            &mut files,
            format!("resources/views/components/c{own}.blade.php"),
            shows,
        );
    }
    add(&mut files, "routes/web.php", routes);
    ends_with("laravel, classes", &files, "/r1");
}

#[test]
fn tables_and_elements_that_use_each_other_in_cakephp() {
    let mut files = Files::new();
    add(
        &mut files,
        "composer.json",
        r#"{"require":{"cakephp/cakephp":"^5.0"},"autoload":{"psr-4":{"App\\":"src/"}}}"#,
    );
    add(&mut files, "bin/cake.php", "<?php");
    add(
        &mut files,
        "config/routes.php",
        "<?php return function ($r) { $r->scope('/', function ($b) { $b->fallbacks(); }); };",
    );
    for own in 0..SIZE {
        let next = after(own, 1);
        let joins = each(|other| format!("$this->belongsTo('T{other}s'); "));
        let finds = each(|other| {
            let (near, far) = (after(other, 1), after(other, 2));
            format!(
                "function f{other}($q) {{ $this->k = $this->T{other}s->f{near}($q); return $this->T{far}s->f{far}($this->k); }}\n"
            )
        });
        add(
            &mut files,
            format!("src/Model/Table/T{own}sTable.php"),
            format!(
                "<?php namespace App\\Model\\Table; class T{own}sTable extends \\Cake\\ORM\\Table {{ public $k; function initialize(array $c): void {{ {joins} }} {finds} }}"
            ),
        );
        let actions = each(|other| {
            let from = others(other, " ?? ", |field| format!("$this->p{field}"));
            let near = after(other, 1);
            format!(
                "public $p{other}; function a{other}() {{ $this->p{other} = {from}; return $this->a{near}($this->T{own}s->f{other}($this->p{other})); }}\n"
            )
        });
        add(
            &mut files,
            format!("src/Controller/T{own}sController.php"),
            format!(
                "<?php namespace App\\Controller; class T{own}sController extends T{next}sController {{ {actions} }}"
            ),
        );
        let elements = each(|other| format!("<?= $this->element('e{other}') ?>\n"));
        add(
            &mut files,
            format!("templates/T{own}s/a0.php"),
            format!("<?php $this->extend('/T{next}s/a0') ?>\n{elements}"),
        );
        add(
            &mut files,
            format!("templates/element/e{own}.php"),
            elements,
        );
    }
    ends_with("cakephp", &files, "T1sController");
}

#[test]
fn route_files_that_load_each_other_in_symfony() {
    let mut files = Files::new();
    add(
        &mut files,
        "composer.json",
        r#"{"require":{"symfony/framework-bundle":"^7.0"},"autoload":{"psr-4":{"App\\":"src/"}}}"#,
    );
    add(&mut files, "bin/console", "<?php");
    add(
        &mut files,
        "src/Controller/Desk.php",
        "<?php namespace App\\Controller; class Desk { function show() {} }",
    );
    // Seven files: each way with no circle in it is a prefix of its own.
    for own in 0..7 {
        let loads: String = (0..7)
            .map(|other| {
                format!("x{other}:\n    resource: \"r{other}.yaml\"\n    prefix: /x{other}\n")
            })
            .collect();
        add(
            &mut files,
            format!("config/routes/r{own}.yaml"),
            format!(
                "{loads}y{own}:\n    path: /y{own}\n    controller: App\\Controller\\Desk::show\n"
            ),
        );
    }
    ends_with("symfony", &files, "/x1/y1");
}
