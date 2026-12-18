//! 25b, "The tests" (D387): a tree of 1 000 component files of about
//! 5 KB, one third each of `.vue`, `.svelte` and `.astro`, each with a
//! template of about 3 KB and a script of about 2 KB, has its map in the
//! time of the tests of D318. The goal of D387 (at most 1 second for the
//! release build) is measured on the computer of the measures of 19a.

use super::harness::TestRepo;

/// The extension, the template and the script of the file `n`, which
/// imports the next file.
fn component(n: usize) -> (String, String) {
    let to = (n + 1) % 1_000;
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

#[test]
fn a_thousand_component_files_have_their_map_in_time() {
    let repo = TestRepo::new();
    repo.write(
        "package.json",
        r#"{ "name": "large", "dependencies": { "vue": "3", "svelte": "5", "astro": "5" } }"#,
    );
    for n in 0..1_000 {
        let (path, text) = component(n);
        repo.write(&path, &text);
    }
    repo.commit_all();
    let start = std::time::Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time.as_secs() < 30, "the map took {time:?}");
    let parts = ran.stdout.matches("\"kind\": \"js-file\"").count()
        + ran.stdout.matches("\"kind\":\"js-file\"").count();
    assert_eq!(parts, 1_000, "each component file is a part");
}
