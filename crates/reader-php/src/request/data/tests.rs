use ikarita_model::{Facts, TableAccess};

use crate::child::PhpFiles;
use crate::{facts, run};

const CAKE: &str = r#"{ "name": "shop/shop", "require": { "cakephp/cakephp": "^5.0" }, "autoload": { "psr-4": { "App\\": "src/" } } }"#;
const LARAVEL: &str = r#"{ "name": "shop/shop", "require": { "laravel/framework": "^12.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#;

fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = PhpFiles::in_memory(files);
    let found = run::run(&repo, &mut memory).expect("a run");
    facts::facts(&repo, &found, &mut memory).expect("the facts")
}

/// The tables of the methods with this name: `r orders`, with `~` for one
/// that is not sure.
fn tables(facts: &Facts, method: &str) -> Vec<String> {
    let own = facts.tables.iter();
    let own = own.filter(|fact| fact.from.member.as_deref() == Some(method));
    let mut found: Vec<String> = own
        .map(|fact| {
            let access = match fact.access {
                TableAccess::Read => "r",
                TableAccess::Write => "w",
            };
            let sign = if fact.sure { "" } else { "~" };
            format!("{access} {sign}{}", fact.table)
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

#[test]
fn a_method_that_changes_the_table_for_one_query_does_not_name_it() {
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        (
            "src/Model/Table/OrdersTable.php",
            "<?php namespace App\\Model\\Table; class OrdersTable extends \\Cake\\ORM\\Table {
                function old() { $this->setTable('old_orders'); }
                function last() { return $this->find()->first(); } }",
        ),
    ]);
    assert_eq!(tables(&facts, "last"), ["r orders"]);
}

#[test]
fn the_method_of_a_base_class_uses_the_table_of_the_class_below_it() {
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        (
            "src/Controller/AppController.php",
            "<?php namespace App\\Controller; class AppController extends \\Cake\\Controller\\Controller {
                protected function one($id) { return $this->fetchTable()->get($id); } }",
        ),
        (
            "src/Controller/OrdersController.php",
            "<?php namespace App\\Controller; class OrdersController extends AppController {
                function view($id) { $this->one($id); } }",
        ),
    ]);
    assert_eq!(tables(&facts, "one"), ["r orders"]);
    // The base class alone names no table, and that is no gap.
    assert!(facts.open_queries.is_empty(), "{:?}", facts.open_queries);
}

#[test]
fn a_table_that_only_the_run_knows_is_an_open_query_and_no_table() {
    let facts = facts_of(&[
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        (
            "app/Export.php",
            "<?php namespace App; use Illuminate\\Support\\Facades\\DB; class Export {
                function run($name) { return DB::table($name)->get(); } }",
        ),
    ]);
    assert!(facts.tables.is_empty());
    let open: Vec<_> = facts
        .open_queries
        .iter()
        .map(|open| open.from.member.as_deref())
        .collect();
    assert_eq!(open, [Some("run")]);
}

#[test]
fn two_methods_that_call_each_other_end() {
    let facts = facts_of(&[
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        (
            "app/Models/Order.php",
            "<?php namespace App\\Models; use Illuminate\\Database\\Eloquent\\Model; class Order extends Model {
                function one() { return $this->two()->first(); }
                function two() { if ($this->id) { return $this->one(); } return $this->newQuery(); } }",
        ),
    ]);
    assert_eq!(tables(&facts, "one"), ["r orders"]);
}

/// The tables of the method `run` of a CakePHP class with this body, and
/// the number of its queries with no name.
fn cake(body: &str) -> (Vec<String>, usize) {
    let code = format!(
        "<?php namespace App\\Service; use Cake\\ORM\\TableRegistry; class Report {{ function run($name, $flag) {{ {body} }} }}"
    );
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        (
            "src/Model/Table/AnswersTable.php",
            "<?php namespace App\\Model\\Table; class AnswersTable extends \\Cake\\ORM\\Table {
                function initialize(array $config): void {
                    $this->belongsto('Pupils');
                    $this->belongsToMany('Labels');
                    $this->belongsToMany('Marks', ['joinTable' => 'given_marks']); } }",
        ),
        ("src/Service/Report.php", &code),
    ]);
    (tables(&facts, "run"), facts.open_queries.len())
}

#[test]
fn a_join_of_cakephp_reads_the_tables_that_its_text_names() {
    let list = "['Lessons' => ['table' => 'lessons', 'type' => 'LEFT', 'conditions' => ['Lessons.id = Answers.lesson_id']]]";
    let find = "TableRegistry::get('Answers')->find()->select(['id'])";
    for body in [
        format!("{find}->join({list});"),
        format!("$join = {list}; {find}->join($join);"),
        format!(
            "$join = []; if ($flag) {{ $join['Lessons'] = ['table' => 'lessons']; }} {find}->join($join);"
        ),
        format!(
            "$join = []; $join[] = ['table' => 'lessons', 'alias' => 'L']; {find}->join($join);"
        ),
        format!("$join = []; $join = array_merge($join, {list}); {find}->join($join);"),
        format!("$join = []; $join += {list}; {find}->join($join);"),
        format!("{find}->join(['table' => 'lessons', 'alias' => 'L', 'type' => 'LEFT']);"),
        format!("{find}->leftJoin(['L' => 'lessons'], ['L.id = Answers.lesson_id']);"),
        format!("{find}->innerJoin('lessons', 'a = b');"),
        format!("{find}->rightJoin(['L' => ['table' => 'lessons']]);"),
        format!("TableRegistry::get('Answers')->find('all', ['join' => {list}]);"),
        format!("TableRegistry::get('Answers')->find('all', join: {list});"),
    ] {
        assert_eq!(
            cake(&body),
            (vec!["r answers".into(), "r lessons".into()], 0),
            "{body}"
        );
    }
}

#[test]
fn a_join_with_a_query_is_no_gap_and_one_with_a_made_name_is() {
    let find = "TableRegistry::get('Answers')->find()";
    let sub = "$sub = TableRegistry::get('Lessons')->find();";
    for body in [
        format!("{sub} {find}->join(['L' => ['table' => $sub, 'type' => 'LEFT']]);"),
        format!("{sub} {find}->leftJoin(['L' => $sub], []);"),
    ] {
        assert_eq!(
            cake(&body),
            (vec!["r answers".into(), "r lessons".into()], 0),
            "{body}"
        );
    }
    for body in [
        format!("{find}->join(['L' => ['table' => $name]]);"),
        format!("{find}->join($name);"),
        format!("{find}->join(['L' => ['table' => 'old_' . $name]]);"),
        format!("{find}->join(['L' => ['table' => '(SELECT id FROM lessons)']]);"),
        format!("{find}->contain($name);"),
        format!("{find}->contain('Unknown');"),
    ] {
        assert_eq!(cake(&body), (vec!["r answers".into()], 1), "{body}");
    }
}

#[test]
fn a_closure_has_its_own_variables() {
    let q = "$q = TableRegistry::get('Answers')->find();";
    for body in [
        format!(
            "{q} $q->contain(['Pupils' => function ($q) {{ return $q->where([]); }}]); $q->contain('Pupils');"
        ),
        format!("{q} $q->matching('Pupils', fn ($q) => $q->where([])); $q->contain('Pupils');"),
    ] {
        let tables = vec!["r answers".to_owned(), "r pupils".to_owned()];
        assert_eq!(cake(&body), (tables, 0), "{body}");
    }
}

#[test]
fn an_association_reads_its_table_and_the_one_between() {
    let find = "TableRegistry::get('Answers')->find()";
    let all = [
        "r answers",
        "r answers_labels",
        "r given_marks",
        "r labels",
        "r marks",
        "r pupils",
    ];
    for body in [
        format!("{find}->contain(['Pupils' => ['fields' => ['id']], 'Labels', 'Marks']);"),
        format!(
            "$contain = ['Pupils', 'Marks']; $contain[] = 'Labels'; {find}->contain($contain);"
        ),
        "TableRegistry::get('Answers')->find('all', ['contain' => ['Pupils', 'Labels', 'Marks']]);"
            .to_owned(),
        format!("{find}->innerJoinWith('Pupils')->leftJoinWith('Labels')->matching('Marks');"),
    ] {
        let (tables, open) = cake(&body);
        assert_eq!(
            (tables, open),
            (all.map(str::to_owned).to_vec(), 0),
            "{body}"
        );
    }
}

fn laravel(body: &str) -> (Vec<String>, usize) {
    let code = format!(
        "<?php namespace App; use App\\Models\\Order; use Illuminate\\Support\\Facades\\DB; class Report {{ function run($name) {{ {body} }} }}"
    );
    let model = |name: &str, body: &str| {
        format!(
            "<?php namespace App\\Models; use Illuminate\\Database\\Eloquent\\Model; class {name} extends Model {{ {body} }}"
        )
    };
    let order = "function tags() { return $this->belongsToMany(Tag::class); }
        function labels() { return $this->morphToMany(Tag::class, 'marked'); }
        function marks() { return $this->morphToMany(Tag::class, 'marked', 'given_marks'); } function owner() { return $this->morphTo(); }";
    let facts = facts_of(&[
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        ("app/Models/Order.php", &model("Order", order)),
        ("app/Models/Tag.php", &model("Tag", "")),
        ("app/Report.php", &code),
    ]);
    (tables(&facts, "run"), facts.open_queries.len())
}

#[test]
fn a_join_of_laravel_reads_its_table() {
    for body in [
        "Order::query()->join('users as u', 'u.id', '=', 'orders.user_id')->get();",
        "Order::where('a', 1)->leftJoin('users', fn ($join) => $join->on('a', 'b'))->get();",
        "Order::query()->crossJoin('users')->get();",
        "DB::table('orders')->rightJoin('users', 'a', 'b')->get();",
        "$users = DB::table('users'); Order::query()->joinSub($users, 'u', 'a', 'b')->get();",
        "$users = DB::table('users'); DB::table('orders')->union($users)->get();",
    ] {
        assert_eq!(
            laravel(body),
            (vec!["r orders".into(), "r users".into()], 0),
            "{body}"
        );
    }
    for body in [
        "Order::query()->join($name, 'a', 'b')->get();",
        "Order::query()->join(DB::raw('(select 1) as x'), 'a', 'b')->get();",
        "Order::query()->with('owner')->get();",
    ] {
        assert_eq!(laravel(body), (vec!["r orders".into()], 1), "{body}");
    }
    assert_eq!(laravel("DB::select('select * from users');"), (vec![], 1));
    // The text between the items of a list is no table.
    assert_eq!(
        laravel("Order::all()->join(', ');"),
        (vec!["r orders".into()], 0)
    );
}

#[test]
fn a_relation_with_a_table_between_reads_both() {
    let all = ["r order_tag", "r orders", "r tags"].map(str::to_owned);
    for body in [
        "Order::with('tags')->get();",
        "Order::whereHas('tags', fn ($tags) => $tags->where('a', 1))->get();",
        "Order::first()->tags()->get();",
        "$order = Order::first(); $order->load(['tags']);",
        "Order::first()->tags;",
    ] {
        assert_eq!(laravel(body), (all.to_vec(), 0), "{body}");
    }
}

#[test]
fn the_table_between_of_a_morph_relation_has_its_own_name() {
    let tables = |between: &str| vec![format!("r {between}"), "r orders".into(), "r tags".into()];
    let marks = laravel("Order::with('marks')->get();");
    assert_eq!(marks, (tables("given_marks"), 0));
    let labels = laravel("Order::with('labels')->get();");
    assert_eq!(labels, (tables("markeds"), 0));
}

#[test]
fn a_transaction_gives_what_its_closure_gives() {
    let body = "$order = DB::transaction(function (): Order { $order = new Order(); return $order; }); $order->tags;";
    let tables = vec!["r order_tag".to_owned(), "r tags".to_owned()];
    assert_eq!(laravel(body), (tables, 0));
}

/// The table of each model, with its file.
fn models(facts: &Facts) -> Vec<(&str, &str)> {
    let own = facts.model_tables.iter();
    own.map(|fact| (fact.path.as_str(), fact.table.as_str()))
        .collect()
}

#[test]
fn a_model_has_its_table_and_a_base_class_only_with_a_proof() {
    let base = "<?php namespace App\\Models; class Model extends \\Illuminate\\Database\\Eloquent\\Model {}";
    let order = "<?php namespace App\\Models; class Order extends Model {}";
    let user = "<?php namespace App\\Models; class User extends Model {}";
    let admin =
        "<?php namespace App\\Models; class Admin extends User { protected $table = 'staff'; }";
    let desk = "<?php namespace App; use App\\Models\\User; class Desk { function all() { return User::all(); } }";
    let mut files = vec![
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        ("app/Models/Model.php", base),
        ("app/Models/Order.php", order),
        ("app/Models/User.php", user),
        ("app/Models/Admin.php", admin),
    ];
    let expected = [
        ("app/Models/Admin.php", "staff"),
        ("app/Models/Order.php", "orders"),
    ];
    assert_eq!(models(&facts_of(&files)), expected);
    // Another file uses the table of the base class.
    files.push(("app/Desk.php", desk));
    let facts = facts_of(&files);
    assert_eq!(models(&facts)[..2], expected);
    assert_eq!(models(&facts)[2..], [("app/Models/User.php", "users")]);
}

#[test]
fn a_table_class_of_cakephp_has_its_table_and_an_entity_has_none() {
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        (
            "src/Model/Entity/Order.php",
            "<?php namespace App\\Model\\Entity; class Order extends \\Cake\\ORM\\Entity {}",
        ),
        (
            "src/Model/Table/OrdersTable.php",
            "<?php namespace App\\Model\\Table; class OrdersTable extends \\Cake\\ORM\\Table {
                function initialize(array $config): void { $this->setTable('shop_orders'); } }",
        ),
    ]);
    assert_eq!(
        models(&facts),
        [("src/Model/Table/OrdersTable.php", "shop_orders")]
    );
    // The table of a model is no use of a request.
    assert!(facts.tables.iter().all(|fact| fact.from.member.is_some()));
}
