//! 25b, "The tests" (D387): a tree of 1 000 component files of about
//! 5 KB, one third each of `.vue`, `.svelte` and `.astro`, each with a
//! template of about 3 KB and a script of about 2 KB, has its map in the
//! time of the tests of D318. The goal of D387 (at most 1 second for the
//! release build) is measured on the computer of the measures of 19a.

use crate::count;
use crate::harness::TestRepo;

/// The extension, the template and the script of the file `n`, which
/// imports the next file.
fn component(n: usize, all: usize) -> (String, String) {
    let to = (n + 1) % all;
    let extension = ["vue", "svelte", "astro"][n % 3];
    let next = ["vue", "svelte", "astro"][to % 3];
    let template: String = (0..60)
        .map(|k| format!("  <p class=\"row\">The line {k} of the page {n}.</p>\n"))
        .collect();
    let script: String = (0..45)
        .map(|k| format!("export const value{k} = \"a text {k}\";\n"))
        .collect();
    let import = format!("import Next from \"../d{}/c{to}.{next}\";\n", to % 20);
    let text = match extension {
        "astro" => {
            format!("---\n// Component {n}.\n\n{import}{script}---\n<div>\n{template}</div>\n")
        }
        "vue" => format!(
            "<template>\n{template}</template>\n<script setup lang=\"ts\">\n// Component {n}.\n\n{import}{script}</script>\n"
        ),
        _ => format!(
            "<script lang=\"ts\">\n// Component {n}.\n\n{import}{script}</script>\n<div>\n{template}</div>\n"
        ),
    };
    (format!("src/d{}/c{n}.{extension}", n % 20), text)
}

pub fn write(repo: &TestRepo, all: usize) {
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "vue": "3", "svelte": "5", "astro": "5" } }"#,
    );
    for n in 0..all {
        let (path, text) = component(n, all);
        repo.write(&path, &text);
    }
}

pub fn check(map: &str, all: usize) {
    assert_eq!(
        count(map, "\"kind\":\"js-file\""),
        all,
        "each component file"
    );
}
