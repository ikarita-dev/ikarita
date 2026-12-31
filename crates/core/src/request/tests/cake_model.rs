//! `Model/` of a CakePHP app: the tables come first, a type of the database
//! code asks nothing, and each picture has the same number of tables.

use ikarita_model::ModelTable;
use ikarita_model::{
    FactKind, Facts, Map, Place, ReaderId, StableName, Stop, TableAccess, TableFact,
};

use super::cake::{
    DATABASE, FOLDER, TABLES, cake, drawn, file, garden, lines, php, text, to_database,
};
use super::maps::{made, part, uses};
use crate::build::CoreMap;
use crate::places::LevelPlaces;
use crate::request::data::tables;
use crate::run::ReaderFacts;
use crate::tests::name;

const MODEL: &str = "php-folder:src/Model";
const ENTITIES: &str = "php-folder:src/Model/Entity";
const BED: &str = "src/Model/Entity/Bed.php";

/// The garden with `count` more tables and entities: its entities only extend
/// the class of the ORM.
fn planted(count: usize) -> CoreMap {
    let mut map = garden(1);
    let mut paths = Vec::new();
    for at in 0..count {
        let table = format!("src/Model/Table/T{at}Table.php");
        let entity = format!("src/Model/Entity/A{at}.php");
        map.parts.extend([file(&table), file(&entity)]);
        map.relations.push(uses(
            &php(&table),
            &php(&entity),
            FactKind::Import,
            Some("A"),
        ));
        map.relations
            .extend([to_database(&table), to_database(&entity)]);
        paths.push((at, table));
    }
    let types = |own: &&mut ikarita_model::Relation| own.from.as_str().contains("/Entity/");
    for own in map.relations.iter_mut().filter(types) {
        own.found[0].place = Place::line(own.from.key(), 3);
    }
    let mut core = cake(made(map.parts, map.relations));
    for (at, path) in paths {
        let own = [(format!("t{at}"), crate::request::work::Access::default())];
        core.work.models.insert(path, own.into_iter().collect());
    }
    core.work.counts.insert(name("php-app:."), count + 2);
    let entities = core.map.parts.iter().map(|part| part.code.path.clone());
    let entities = entities.filter(|path| path.contains("/Entity/"));
    core.work.only_types = entities.map(|path| (path, Some(3))).collect();
    core
}

/// The rows in the frame, from the top.
fn rows(drawn: &LevelPlaces, below: &str) -> Vec<String> {
    let mut own: Vec<_> = drawn
        .boxes
        .iter()
        .filter(|item| item.part.key().starts_with(below) && item.part.key() != below)
        .collect();
    own.sort_by_key(|item| (item.y, item.x));
    own.iter().map(|item| item.part.key().to_owned()).collect()
}

#[test]
fn an_entity_asks_nothing_and_its_card_keeps_the_relation() {
    let core = planted(0);
    let own = drawn(&core, ENTITIES);
    assert_eq!(text(&own, &php(BED)), "");
    assert!(own.boxes.iter().all(|item| item.part != name(DATABASE)));
    assert!(lines(&own).is_empty(), "{:?}", lines(&own));
    let is_bed = |from: &StableName| *from == name(&php(BED));
    let mut kept = core.map.relations.iter();
    assert!(kept.any(|own| is_bed(&own.from) && own.to == name(DATABASE)));
}

#[test]
fn the_folder_with_the_tables_is_first_and_open() {
    for count in [0, 24] {
        let own = drawn(&planted(count), MODEL);
        let rows = rows(&own, "src/Model/");
        assert_eq!(rows[0], "src/Model/Table", "{count}");
        assert!(rows[1].starts_with("src/Model/Table/"), "{count}");
        // The entities are one closed row, the last one.
        let entities = rows
            .iter()
            .filter(|row| row.starts_with("src/Model/Entity"));
        assert_eq!(
            entities.collect::<Vec<_>>(),
            ["src/Model/Entity"],
            "{count}"
        );
        let files = if count == 0 { "1 file" } else { "25 files" };
        assert_eq!(text(&own, ENTITIES), files);
    }
}

#[test]
fn the_folder_with_the_tables_is_open_beside_many_folders() {
    let mut core = planted(8);
    for at in 0..7 {
        let folder = format!("src/Model/F{at}");
        let own = part(&FOLDER, &folder, &format!("F{at}"), Some(MODEL));
        core.map
            .parts
            .extend([own, file(&format!("{folder}/One.php"))]);
    }
    core.map = made(core.map.parts, core.map.relations);
    let own = drawn(&core, MODEL);
    let all = rows(&own, "src/Model/");
    assert_eq!(all[0], "src/Model/Table");
    let below = all.iter().filter(|row| row.starts_with("src/Model/Table/"));
    assert!(below.count() >= 1, "{all:?}");
}

fn table_facts(map: &Map) -> Vec<ReaderFacts> {
    let mut facts = Facts::default();
    let mut paths = map.parts.iter().map(|part| part.code.path.clone());
    let beds = paths.find(|path| path.ends_with("BedsTable.php"));
    facts.model_tables = vec![ModelTable {
        path: beds.expect("the table"),
        table: "beds".to_owned(),
    }];
    facts.tables = vec![TableFact {
        from: Stop::member("src/Services/Rain.php", "fall"),
        table: "countries".to_owned(),
        access: TableAccess::Read,
        sure: true,
        place: Place::line("src/Services/Rain.php", 7),
    }];
    vec![ReaderFacts {
        reader: ReaderId::Php,
        facts,
    }]
}

#[test]
fn a_table_of_a_package_counts_in_the_number_of_each_picture() {
    let map = garden(1);
    let own = tables(&map, &table_facts(&map));
    let own = &own[&name("php-app:.")];
    let names: Vec<(&str, usize)> = own
        .iter()
        .map(|table| (table.name.as_str(), table.models.len()))
        .collect();
    assert_eq!(names, [("beds", 1), ("countries", 0)]);
}

#[test]
fn the_picture_of_the_tables_says_n_of_the_same_number() {
    let own = drawn(&planted(3), TABLES);
    assert!(text(&own, DATABASE).starts_with("5 of 5 tables\n"));
}
