//! The addresses that reach each file of a Next.js app (33g, "The addresses to check"): one small app for each rule.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_exec::LanguageRunner;
use ikarita_model::{Facts, Reader, Stop};
use ikarita_reader_js::JsReader;

use super::harness::RepoCopy;
use super::request::sign;

const PACKAGE: (&str, &str) = (
    "package.json",
    "{ \"name\": \"clinic\", \"dependencies\": { \"next\": \"^16.0.0\", \"react\": \"^19.0.0\" } }\n",
);

fn facts(files: &[(&str, &str)]) -> Facts {
    let files = files.iter().chain([&PACKAGE]);
    let files = files.map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()));
    let copy = RepoCopy::of(&files.collect()).expect("the files");
    let runner = LanguageRunner::new(&copy.tree.root).expect("a runner");
    JsReader.read(&copy.tree, &runner).expect("the facts")
}

/// The stops that a stop reaches, as the core follows them (33b).
fn reached<'f>(facts: &'f Facts, from: &'f Stop, only_sure: bool) -> BTreeSet<&'f Stop> {
    let mut found = BTreeSet::new();
    let mut front = vec![from];
    while let Some(at) = front.pop() {
        if found.insert(at) {
            let next = facts.steps.iter().filter(|step| step.from == *at);
            front.extend(next.filter(|own| own.sure || !only_sure).map(|own| &own.to));
        }
    }
    found
}

/// Each file with its addresses, `~` for an approximate one.
fn addresses(facts: &Facts) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
    for start in &facts.starts {
        let to = start.to.as_ref().expect("a stop");
        for sure in [true, false] {
            for stop in reached(facts, to, sure) {
                let own = found.entry(stop.path.clone()).or_default();
                *own.entry(start.label.clone()).or_default() |= sure;
            }
        }
    }
    let line = |(label, sure): (String, bool)| format!("{}{label}", sign(sure));
    let rows = found.into_iter();
    rows.map(|(path, all)| (path, all.into_iter().map(line).collect()))
        .collect()
}

fn check(files: &[(&str, &str)], expected: &[(&str, &[&str])]) {
    let found = addresses(&facts(files));
    for (path, own) in expected {
        let found = found.get(*path).map_or(&[] as &[String], Vec::as_slice);
        assert_eq!(found, *own, "{path}");
    }
}

#[test]
fn a_page_has_the_layouts_above_it_and_an_address_with_no_page_has_none() {
    check(
        &[
            (
                "app/layout.tsx",
                "import { Bar } from '../ui/bar';\nexport default function L({ children }) { return <Bar>{children}</Bar>; }\n",
            ),
            (
                "app/page.tsx",
                "export default function P() { return <p />; }\n",
            ),
            (
                "app/pets/layout.tsx",
                "export default function L({ children }) { return children; }\n",
            ),
            (
                "app/pets/error.tsx",
                "'use client';\nexport default function E() { return <p />; }\n",
            ),
            (
                "app/pets/[id]/page.tsx",
                "export default function P() { return <p />; }\n",
            ),
            (
                "app/api/pets/route.ts",
                "export function GET() { return Response.json([]); }\n",
            ),
            (
                "ui/bar.tsx",
                "export function Bar({ children }) { return <nav>{children}</nav>; }\n",
            ),
            (
                "proxy.ts",
                "export function proxy() {}\nexport const config = { matcher: ['/pets/:path*', '/api/:path*'] };\n",
            ),
        ],
        &[
            ("app/layout.tsx", &["/", "/pets/[id]"]),
            ("ui/bar.tsx", &["/", "/pets/[id]"]),
            ("app/pets/layout.tsx", &["/pets/[id]"]),
            ("app/pets/error.tsx", &["~/pets/[id]"]),
            ("proxy.ts", &["/pets/[id]", "GET /api/pets"]),
        ],
    );
}

#[test]
fn only_the_name_that_the_code_takes_counts_also_through_an_index() {
    check(
        &[
            (
                "app/one/page.tsx",
                "import { findPet } from '../../lib';\nimport type { Owner } from '../../lib/owners';\nexport default async function P() { return <p>{await findPet()}</p>; }\n",
            ),
            (
                "app/two/page.tsx",
                "import * as lib from '../../lib';\nexport default async function P() { return <p>{await lib.findOwner()}</p>; }\n",
            ),
            (
                "app/three/page.tsx",
                "import * as lib from '../../lib';\nexport default async function P() { return <p>{show(lib)}</p>; }\n",
            ),
            (
                "lib/index.ts",
                "export * from './pets';\nexport { owner as findOwner } from './owners';\n",
            ),
            (
                "lib/pets.ts",
                "import { ask } from './ask';\nexport function findPet() { return ask('pets'); }\nexport function addPet() { return 1; }\n",
            ),
            (
                "lib/owners.ts",
                "import { log } from './log';\nexport type Owner = { id: number };\nconst owner = () => log();\nexport { owner };\n",
            ),
            (
                "lib/ask.ts",
                "export const ask = async (table: string) => table;\n",
            ),
            ("lib/log.ts", "export const log = () => 1;\n"),
        ],
        &[
            ("lib/index.ts", &["/one", "~/three", "/two"]),
            ("lib/pets.ts", &["/one", "~/three"]),
            ("lib/ask.ts", &["/one", "~/three"]),
            ("lib/owners.ts", &["~/three", "/two"]),
            ("lib/log.ts", &["~/three", "/two"]),
        ],
    );
}

#[test]
fn an_action_and_a_call_of_an_address_lead_to_the_pages_that_use_them() {
    check(
        &[
            (
                "app/pets/page.tsx",
                "import { Search } from '../../ui/search';\nexport default function P() { return <Search />; }\n",
            ),
            (
                "app/pets/new/page.tsx",
                "import { Form } from '../../../ui/form';\nimport { addPet } from './actions';\nexport default function P() { return <Form action={addPet} />; }\n",
            ),
            (
                "app/pets/new/actions.ts",
                "'use server';\nimport { insert } from '../../../db/write';\nexport async function addPet() { await insert(); }\nexport async function unused() {}\n",
            ),
            (
                "app/api/pets/route.ts",
                "import { all } from '../../../db/read';\nimport { insert } from '../../../db/write';\nexport async function GET() { return Response.json(await all()); }\nexport async function POST() { return Response.json(await insert()); }\n",
            ),
            (
                "app/api/pets/[id]/route.ts",
                "import { one } from '../../../../db/one';\nexport async function GET() { return Response.json(await one()); }\n",
            ),
            (
                "ui/search.tsx",
                "'use client';\nimport axios from 'axios';\nexport function Search() { axios.get('/api/pets'); fetch(`/api/pets/${id}`); return <input />; }\n",
            ),
            (
                "ui/form.tsx",
                "'use client';\nexport function Form({ action }) { return <form action={action} />; }\n",
            ),
            ("db/read.ts", "export const all = async () => [];\n"),
            ("db/one.ts", "export const one = async () => 1;\n"),
            ("db/write.ts", "export const insert = async () => 1;\n"),
        ],
        &[
            ("app/pets/new/actions.ts", &["/pets/new"]),
            ("ui/search.tsx", &["/pets"]),
            ("db/write.ts", &["/pets/new", "POST /api/pets"]),
            ("db/one.ts", &["~/pets", "GET /api/pets/[id]"]),
        ],
    );
}

#[test]
fn the_pages_folder_has_its_frame_and_each_function_of_a_file_is_its_own() {
    check(
        &[
            (
                "pages/_app.tsx",
                "import { theme } from '../lib/theme';\nexport default function A({ Component }) { theme(); return <Component />; }\n",
            ),
            (
                "pages/index.tsx",
                "import { small } from '../lib/words';\nexport default function P() { return <p>{small()}</p>; }\n",
            ),
            (
                "pages/about.tsx",
                "import dynamic from 'next/dynamic';\nconst Chart = dynamic(() => import('../ui/chart'));\nexport default function P() { return <Chart />; }\n",
            ),
            (
                "pages/api/pets.ts",
                "import { large } from '../../lib/words';\nexport default function handler(req, res) { res.json(large()); }\n",
            ),
            ("lib/theme.ts", "export const theme = () => 1;\n"),
            (
                "lib/words.ts",
                "import { cut } from './cut';\nexport const small = () => cut();\nexport const large = () => 1;\n",
            ),
            ("lib/cut.ts", "export const cut = () => 1;\n"),
            (
                "ui/chart.tsx",
                "export default function Chart() { return <svg />; }\n",
            ),
        ],
        &[
            ("lib/theme.ts", &["/", "/about"]),
            ("lib/cut.ts", &["/"]),
            ("lib/words.ts", &["/", "ANY /api/pets"]),
            ("ui/chart.tsx", &["/about"]),
        ],
    );
}
