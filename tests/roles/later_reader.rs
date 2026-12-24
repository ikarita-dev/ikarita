//! A throwaway reader of another language (D204), only for this test: it
//! reads a file `shop.rb` with one line for each part, and gives parts of
//! the five roles. The tool never has it.

use std::fs;

use ikarita_model::{
    CommandRunner, EntryPoint, Fact, FactKind, FactName, Facts, Folder, Interface, PartFact,
    PartKind, Place, Reader, ReaderError, ReaderId, Role, StableName, Text, Tree, UsesFact,
    UsesTarget,
};

const APP: PartKind = PartKind::new("ruby-app", Role::App, "Rails app");
const FOLDER: PartKind = PartKind::new("ruby-folder", Role::Inside, "folder");
const CLASS: PartKind = PartKind::new("ruby-class", Role::Inside, "class");
const TABLES: PartKind = PartKind::new("postgres", Role::Data, "PostgreSQL database");
const SERVICE: PartKind = PartKind::new("gem-service", Role::Outside, "payment API");
const CRON: PartKind = PartKind::new("ruby-cron", Role::Job, "scheduled task");

pub struct LaterReader;

/// The files of the example: a Rails app with two classes in a folder.
pub const FILES: [(&str, &str); 6] = [
    ("shop/Gemfile", "gem \"rails\"\ngem \"stripe\"\n"),
    ("shop/app/models/cart.rb", "class Cart\nend\n"),
    ("shop/app/models/order.rb", "class Order\nend\n"),
    ("shop/app/models/models.rb", "module Models\nend\n"),
    ("shop/config/database.yml", "production:\n"),
    ("shop/config/recurring.yml", "nightly:\n"),
];

fn named(kind: &PartKind, path: &str) -> StableName {
    StableName::of_path(kind, path).expect("a path of the example")
}

fn uses(from: &StableName, to: &StableName, fact: FactKind, path: &str, line: u32) -> UsesFact {
    UsesFact {
        from: from.clone(),
        target: UsesTarget::Part(to.clone()),
        fact,
        name: None,
        place: Place::line(path, line),
    }
}

fn doc(text: &str, path: &str) -> Option<Text> {
    Some(Text {
        text: text.to_owned(),
        place: Place::line(path, 1),
        last_line: 1,
    })
}

impl Reader for LaterReader {
    /// The identifier is only a name in a message: the core has no rule
    /// for one reader.
    fn id(&self) -> ReaderId {
        ReaderId::Wrangler
    }

    fn kinds(&self) -> &'static [PartKind] {
        &[APP, FOLDER, CLASS, TABLES, SERVICE, CRON]
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|file| file.ends_with("Gemfile"))
    }

    fn read(&self, tree: &Tree, _: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let gemfile = "shop/Gemfile";
        let text =
            fs::read_to_string(tree.root.join(gemfile)).map_err(|error| ReaderError::Internal {
                message: error.to_string(),
            })?;
        assert!(text.contains("rails"), "the example is a Rails app");
        let folder = |path: &str| Some(Folder::new(path).expect("a folder"));
        let app = named(&APP, "shop");
        let mut shop = PartFact::new(app.clone(), &APP, "shop", Place::file(gemfile));
        shop.doc_comment = doc("The shop: carts, orders and payments.", gemfile);
        shop.tags = vec!["rails".to_owned()];
        shop.folder = folder("shop");
        shop.entry_points = vec![EntryPoint {
            page: None,
            interface: Interface::Rest,
            label: "POST /orders".to_owned(),
            pattern: "rails-routes".to_owned(),
            place: Place::line(gemfile, 1),
        }];
        let models = named(&FOLDER, "shop/app/models");
        let models_code = Place::file("shop/app/models/models.rb");
        let mut folder_part = PartFact::new(models.clone(), &FOLDER, "models", models_code);
        folder_part.parent = Some(app.clone());
        folder_part.folder = folder("shop/app/models");
        let class = |file: &str, label: &str, text: &str| {
            let path = format!("shop/app/models/{file}");
            let mut part = PartFact::new(named(&CLASS, &path), &CLASS, label, Place::file(&path));
            part.parent = Some(models.clone());
            part.doc_comment = doc(text, &path);
            part.own_files = vec![path];
            part
        };
        let cart = class("cart.rb", "Cart", "What a customer wants to buy.");
        let order = class("order.rb", "Order", "A cart that was paid.");
        let database_file = "shop/config/database.yml";
        let mut tables = PartFact::new(
            named(&TABLES, "shop"),
            &TABLES,
            "shop_production",
            Place::line(database_file, 1),
        );
        tables.facts = vec![Fact {
            name: FactName::DatabaseName,
            value: "shop_production".to_owned(),
        }];
        let stripe = PartFact::new(
            named(&SERVICE, "stripe"),
            &SERVICE,
            "stripe",
            Place::line(gemfile, 2),
        );
        let cron_file = "shop/config/recurring.yml";
        let mut nightly = PartFact::new(
            named(&CRON, "shop/nightly"),
            &CRON,
            "nightly",
            Place::line(cron_file, 1),
        );
        nightly.facts = vec![Fact {
            name: FactName::DefinedIn,
            value: cron_file.to_owned(),
        }];
        let order_file = "shop/app/models/order.rb";
        let uses = vec![
            uses(&order.name, &cart.name, FactKind::Import, order_file, 1),
            uses(&order.name, &tables.name, FactKind::Import, order_file, 1),
            uses(&order.name, &stripe.name, FactKind::Path, order_file, 2),
            uses(&nightly.name, &order.name, FactKind::Path, cron_file, 1),
        ];
        let mut facts = Facts {
            parts: vec![shop, folder_part, cart, order, tables, stripe, nightly],
            uses,
            ..Facts::default()
        };
        facts.sort();
        Ok(facts)
    }
}
