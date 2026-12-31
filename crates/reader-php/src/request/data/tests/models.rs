//! The table of a model (D894).

use super::{CAKE, LARAVEL, facts_of};
use ikarita_model::Facts;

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

/// A garden whose table classes have a parent with this start of its class,
/// and one more file.
fn garden(parent: &str, more: (&'static str, &str)) -> Facts {
    let parent = format!(
        "<?php namespace App\\Model\\Table; {parent} class BaseTable extends \\Cake\\ORM\\Table {{
            function initialize(array $config): void {{ $this->addBehavior('Timestamp'); }}
            function newest() {{ return $this->find()->orderBy(['created' => 'DESC'])->first(); }}
            function keep($row) {{ return $this->saveOrFail($row); }} }}"
    );
    facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        ("src/Model/Table/BaseTable.php", &parent),
        (
            "src/Model/Table/BedsTable.php",
            "<?php namespace App\\Model\\Table; class BedsTable extends BaseTable {
                function initialize(array $config): void { parent::initialize($config); $this->hasMany('Plants'); }
                function wide() { return $this->newest(); } }",
        ),
        (
            "src/Model/Table/PlantsTable.php",
            "<?php namespace App\\Model\\Table; class PlantsTable extends BaseTable {}",
        ),
        more,
    ])
}

#[test]
fn a_parent_of_table_classes_with_no_name_of_a_table_is_no_table() {
    let desk = |table: &str| {
        format!(
            "<?php namespace App\\Controller; class DeskController extends \\Cake\\Controller\\Controller {{
                function index() {{ $this->fetchTable('{table}')->find()->all(); }} }}"
        )
    };
    let beds = desk("Beds");
    for parent in ["abstract", ""] {
        let facts = garden(parent, ("src/Controller/DeskController.php", &beds));
        // The methods of the parent ask the tables of the classes below it.
        let mut own = facts.tables.iter();
        assert!(
            own.all(|fact| ["beds", "plants"].contains(&fact.table.as_str())),
            "{parent}"
        );
        assert_eq!(
            models(&facts),
            [
                ("src/Model/Table/BedsTable.php", "beds"),
                ("src/Model/Table/PlantsTable.php", "plants"),
            ]
        );
    }
    // A table that the code asks by its name stays one.
    let base = desk("Base");
    let facts = garden("", ("src/Controller/DeskController.php", &base));
    assert_eq!(models(&facts)[0], ("src/Model/Table/BaseTable.php", "base"));
}
