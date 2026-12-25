//! The tests of what a file says about its tables and its side.

use super::tests::read;
use crate::data_calls::Side;

#[test]
fn the_tables_and_the_queries_of_a_file() {
    let file = read(
        "db/bikes.ts",
        "export const bikes = pgTable(\"bikes\", {});\ndb.select().from(bikes);\ndb.insert(bikes).values({});\nprisma.repair.findMany();\ntx.repair.update({});\n",
    );
    assert_eq!(file.tables.len(), 1);
    assert_eq!(file.tables[0].table, "bikes");
    let queries: Vec<(&str, bool, u32)> = file
        .queries
        .iter()
        .map(|own| (own.name.as_str(), own.writes, own.line))
        .collect();
    let all = [
        ("bikes", false, 2),
        ("bikes", true, 3),
        ("repair", false, 4),
        ("repair", true, 5),
    ];
    assert_eq!(queries, all);
}

#[test]
fn only_a_directive_before_the_code_proves_the_side() {
    let side = |text: &str| read("a.ts", text).side;
    assert_eq!(
        side("// A form.\n\"use client\";\nf();\n"),
        Some(Side::Browser)
    );
    assert_eq!(side("'use server';\n"), Some(Side::Actions));
    assert_eq!(side("f();\n\"use client\";\n"), None);
}
