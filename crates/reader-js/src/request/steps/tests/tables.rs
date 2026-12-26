//! Tests of the tables that a library uses by itself, of the relations of a query, and of a library with another address (35c).

use ikarita_model::TableAccess;

use super::*;

const SCHEMA: (&str, &str) = (
    "db/schema.ts",
    r#"import { pgTable, relations } from "drizzle-orm/pg-core";
export const people = pgTable("people", {});
export const visits = pgTable("visits", {});
export const teams = pgTable("teams", {});
export const peopleRelations = relations(people, ({ one, many }) => ({ visits: many(visits), team: one(teams, { fields: [people.id] }) }));
export const visitsRelations = relations(visits, ({ one }) => ({ person: one(people) }));
"#,
);

fn facts_with(files: &[(&str, &str)]) -> Facts {
    let mut all = files.to_vec();
    all.push(NEXT);
    facts(&all)
}

/// The tables that the code of a file uses, out of the schema.
fn tables(facts: &Facts, path: &str) -> Vec<String> {
    let own = facts.tables.iter().filter(|own| own.place.path == path);
    let word = |access| match access {
        TableAccess::Read => "reads",
        TableAccess::Write => "writes",
    };
    let perhaps = |sure: bool| if sure { "" } else { "perhaps " };
    own.map(|own| format!("{}{} {}", perhaps(own.sure), word(own.access), own.table))
        .collect()
}

fn auth(database: &str) -> String {
    format!(
        "import {{ betterAuth }} from \"better-auth\";\nimport {{ drizzleAdapter }} from \"better-auth/adapters/drizzle\";\nimport {{ people, visits, teams }} from \"../db/schema\";\nimport * as schema from \"../db/schema\";\nexport const auth = betterAuth({{\n  database: {database},\n}});\n"
    )
}

const PAGE: (&str, &str) = (
    "app/page.tsx",
    "import { auth } from \"../lib/auth\";\nexport default async function Home() { await auth.api.signInEmail({}); }\n",
);

#[test]
fn the_library_perhaps_uses_the_tables_of_its_adapter() {
    let auth =
        auth("drizzleAdapter(db, { schema: { user: people, session: visits, team: teams } })");
    let files = [SCHEMA, ("lib/auth.ts", auth.as_str()), PAGE];
    assert_eq!(
        way(&files, "/"),
        ["Home", "asks perhaps Better Auth then uses its own tables"]
    );
    // The table of a plugin is not one of a sign-in.
    assert_eq!(
        tables(&facts_with(&files), "lib/auth.ts"),
        [
            "perhaps reads people",
            "perhaps writes people",
            "perhaps reads visits",
            "perhaps writes visits"
        ]
    );
}

#[test]
fn a_whole_database_for_the_library_is_a_gap() {
    let gap = "gap: Better Auth has its own tables: the map does not show which ones it uses.";
    for database in ["drizzleAdapter(db, { schema })", "new Pool({})"] {
        let auth = auth(database);
        let files = [SCHEMA, ("lib/auth.ts", auth.as_str()), PAGE];
        assert_eq!(way(&files, "/"), ["Home", gap]);
    }
    // A call that asks for the session says nothing about them.
    let auth = auth("drizzleAdapter(db, { schema })");
    let page = PAGE.1.replace("signInEmail", "getSession");
    let files = [SCHEMA, ("lib/auth.ts", auth.as_str()), (PAGE.0, &page)];
    assert_eq!(way(&files, "/"), ["Home"]);
}

#[test]
fn a_query_of_drizzle_reads_the_tables_of_its_relations() {
    let page = "import { db } from \"../db\";\nexport default async function Home() {\n  return db.query.visits.findMany({ with: { person: { with: { team: true } } } });\n}\n";
    let facts = facts_with(&[SCHEMA, ("app/page.tsx", page)]);
    assert_eq!(
        tables(&facts, "app/page.tsx"),
        ["reads people", "reads teams", "reads visits"]
    );
    let other = page.replace("person:", "nobody:");
    let gaps = way(&[SCHEMA, ("app/page.tsx", &other)], "/");
    let gap = "gap: It also reads a relation of a table that the map cannot tell.";
    assert_eq!(gaps, ["Home", gap]);
}

#[test]
fn a_query_of_prisma_reads_the_models_of_its_relations() {
    let schema = "model Team {\n  id String @id\n  name String\n  members TeamMember[]\n}\nmodel TeamMember {\n  team Team @relation(fields: [id], references: [id])\n  @@map(\"team_members\")\n}\n";
    let page = |query: &str| {
        format!(
            "import {{ prisma }} from \"../lib/prisma\";\nexport default async function Home() {{\n  return prisma.team.findFirst({query});\n}}\n"
        )
    };
    let all = |query: &str| {
        let page = page(query);
        let files = [
            ("prisma/schema.prisma", schema),
            ("app/page.tsx", page.as_str()),
        ];
        (
            tables(&facts_with(&files), "app/page.tsx"),
            way(&files, "/"),
        )
    };
    let both = ["reads Team", "reads team_members"];
    assert_eq!(all("{ include: { members: true } }").0, both);
    // A column is no relation, and no gap.
    let select = all("{ select: { name: true, members: { select: { id: true } } } }");
    assert_eq!(
        (select.0, select.1.len()),
        (both.map(str::to_owned).to_vec(), 1)
    );
    assert_eq!(
        all("{ include: { _count: { select: { members: true } } } }").0,
        both
    );
    let perhaps = all("{ include: { members: withMembers } }").0;
    assert_eq!(perhaps, ["reads Team", "perhaps reads team_members"]);
    assert_eq!(all("{ include }").1.len(), 2);
}

#[test]
fn a_library_that_always_gets_another_address_does_not_call_its_service() {
    let sure = |options: &str| {
        let page = format!(
            "import OpenAI from \"openai\";\nexport default async function Home() {{ return new OpenAI({options}); }}\n"
        );
        let facts = facts_with(&[("app/page.tsx", &page)]);
        facts.import_uses.first().expect("the use").sure
    };
    assert_eq!(sure("{ apiKey }"), Some(true));
    assert_eq!(sure("{ baseURL: address }"), Some(false));
    assert_eq!(sure("{ baseURL: \"https://other.example/v1\" }"), None);
}

#[test]
fn a_call_of_another_library_with_the_name_of_a_table_is_no_query() {
    let page = "import { pay } from \"../lib/pay\";\nexport default async function Home() {\n  await pay.checkout.visits.create({});\n  await pay.visits.findMany();\n}\n";
    let facts = facts_with(&[SCHEMA, ("app/page.tsx", page)]);
    assert!(tables(&facts, "app/page.tsx").is_empty());
}
