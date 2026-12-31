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

#[test]
fn a_file_that_only_names_a_type_of_the_database_code_asks_nothing() {
    let entity =
        "<?php namespace App\\Model\\Entity; use Cake\\ORM\\Entity; class Bed extends Entity {
        protected function _getSize() { return $this->get('wide') * $this->get('long'); } }";
    let rule = "<?php namespace App\\Model\\Rule; use Cake\\ORM\\RulesChecker; use Cake\\ORM\\Query\\SelectQuery;
        class Free { function add(RulesChecker $rules, SelectQuery $query) { return $rules; } }";
    let slug = "<?php namespace App\\Model\\Behavior; use Cake\\ORM\\Behavior; class SlugBehavior extends Behavior {
        function slug($text) { return strtolower($text); } }";
    let count = "<?php namespace App\\Model\\Behavior; use Cake\\ORM\\Behavior; class CountBehavior extends Behavior {
        function all() { return $this->_table->find()->count(); } }";
    let table =
        "<?php namespace App\\Model\\Table; use Cake\\ORM\\Table; class BedsTable extends Table {}";
    let old = "<?php namespace App; use Cake\\ORM\\TableRegistry; class Old {
        function all() { return TableRegistry::getTableLocator()->get('Beds')->find()->all(); } }";
    let raw = "<?php namespace App; use Cake\\Datasource\\ConnectionManager; class Raw {
        function all() { return ConnectionManager::get('default')->execute('SELECT 1'); } }";
    let lazy = "<?php namespace App; use Cake\\ORM\\Locator\\LocatorAwareTrait; class Lazy { use LocatorAwareTrait;
        function all() { return $this->fetchTable('Beds')->find()->all(); } }";
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        ("src/Model/Entity/Bed.php", entity),
        ("src/Model/Rule/Free.php", rule),
        ("src/Model/Behavior/SlugBehavior.php", slug),
        ("src/Model/Behavior/CountBehavior.php", count),
        ("src/Model/Table/BedsTable.php", table),
        ("src/Old.php", old),
        ("src/Raw.php", raw),
        ("src/Lazy.php", lazy),
    ]);
    let only: Vec<&str> = facts
        .only_types
        .iter()
        .map(|own| own.path.as_str())
        .collect();
    assert_eq!(
        only,
        [
            "src/Model/Behavior/SlugBehavior.php",
            "src/Model/Entity/Bed.php",
            "src/Model/Rule/Free.php",
        ]
    );
    // The card still has the relation of each file.
    let uses = |path: &str| facts.packages.iter().any(|own| own.place.path == path);
    assert!(only.iter().all(|path| uses(path)));
}

#[test]
fn a_class_that_extends_the_table_class_of_a_package_has_its_table() {
    let facts = facts_of(&[
        ("composer.json", CAKE),
        ("bin/cake.php", "<?php"),
        (
            "src/Model/Table/SeedsTable.php",
            "<?php namespace App\\Model\\Table; use Barn\\Model\\Table\\Table; class SeedsTable extends Table {}",
        ),
    ]);
    assert_eq!(
        models(&facts),
        [("src/Model/Table/SeedsTable.php", "seeds")]
    );
}

#[test]
fn an_attribute_of_laravel_names_the_table_of_a_model() {
    let model = |class: &str, attribute: &str| {
        format!(
            "<?php namespace App\\Models; use Illuminate\\Database\\Eloquent\\Attributes\\Table; use Illuminate\\Database\\Eloquent\\Model;
            {attribute} final class {class} extends Model {{}}"
        )
    };
    let (named, first) = (
        model("Key", "#[Table(name: 'door_keys')]"),
        model("Bill", "#[Table('old_bills')]"),
    );
    // Another argument is no name.
    let other = model("Seat", "#[Table(key: 'number')]");
    let facts = facts_of(&[
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        ("app/Models/Bill.php", &first),
        ("app/Models/Key.php", &named),
        ("app/Models/Seat.php", &other),
    ]);
    let expected = [
        ("app/Models/Bill.php", "old_bills"),
        ("app/Models/Key.php", "door_keys"),
        ("app/Models/Seat.php", "seats"),
    ];
    assert_eq!(models(&facts), expected);
}

#[test]
fn a_file_of_laravel_that_only_names_a_model_asks_nothing() {
    let cast = "<?php namespace App; use Illuminate\\Database\\Eloquent\\Model; class Money {
        function get(Model $model, $key, $value) { return $value / 100; } }";
    let link = "<?php namespace App; use Illuminate\\Database\\Connection; class Driver {
        function name(Connection $link) { return $link->getDriverName(); } }";
    let raw = "<?php namespace App; use Illuminate\\Database\\Connection; class Raw {
        function all(Connection $link) { return $link->select('SELECT 1'); } }";
    let both = "<?php namespace App; use Illuminate\\Support\\Facades\\DB; class Both {
        function run($do) { return DB::transaction($do); } }";
    let seat = "<?php namespace App\\Models; use Illuminate\\Database\\Eloquent\\Model; class Seat extends Model {}";
    let facts = facts_of(&[
        ("composer.json", LARAVEL),
        ("artisan", "<?php"),
        ("app/Both.php", both),
        ("app/Driver.php", link),
        ("app/Models/Seat.php", seat),
        ("app/Money.php", cast),
        ("app/Raw.php", raw),
    ]);
    let only = facts.only_types.iter().map(|own| own.path.as_str());
    let only: Vec<&str> = only.collect();
    assert_eq!(only, ["app/Driver.php", "app/Money.php"]);
}
